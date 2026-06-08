"""PyCRM-style exported MachineSpec validator for the CRM GE prototype."""

from __future__ import annotations

import argparse
import json
from pathlib import Path


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("path")
    parser.add_argument("--benchmark", required=True)
    args = parser.parse_args()

    data = json.loads(Path(args.path).read_text())
    runs = data["results"] if data.get("kind") == "publication_portfolio" else [data]

    failures: list[str] = []
    for run in runs:
        if args.benchmark != "all-publication" and run["benchmark"] != args.benchmark:
            continue
        for split_name in ("training_cases", "validation_cases"):
            for case in run[split_name]:
                result = simulate(run["machine"], case["events"])
                failures.extend(compare(run["benchmark"], split_name, case, result))

    if failures:
        for failure in failures:
            print(failure)
        raise SystemExit(1)

    print(f"validated {len(runs)} exported machine(s)")


def simulate(machine: dict, events: list[str]) -> dict:
    state = machine["initial_state"]
    counters = list(machine["initial_counters"])
    accepted = False
    failed = False
    undefined = 0
    underflows = 0
    rewards: list[dict | str] = []
    terminal_step = None

    for step, event in enumerate(events):
        if accepted or failed:
            rewards.append("none")
            continue

        step_reward: dict | str = "none"
        applied = apply_transition(machine, state, counters, event)
        if applied is None:
            undefined += 1
            failed = True
            terminal_step = step
        elif applied == "underflow":
            underflows += 1
            failed = True
            terminal_step = step
        else:
            state, counters, reward, terminal = applied
            if reward != "none":
                step_reward = reward
            if terminal == "accept":
                accepted = True
                terminal_step = step
            elif terminal == "fail":
                failed = True
                terminal_step = step

        if not accepted and not failed:
            for _ in range(machine["states"] + len(machine["transitions"]) + 1):
                applied = apply_transition(machine, state, counters, None)
                if applied is None:
                    break
                if applied == "underflow":
                    underflows += 1
                    failed = True
                    terminal_step = step
                    break
                state, counters, reward, terminal = applied
                if reward != "none":
                    step_reward = reward
                if terminal == "accept":
                    accepted = True
                    terminal_step = step
                    break
                if terminal == "fail":
                    failed = True
                    terminal_step = step
                    break

        rewards.append(step_reward)

    return {
        "accepted": accepted,
        "failed": failed,
        "undefined": undefined,
        "underflows": underflows,
        "early_terminal": accepted and terminal_step is not None and terminal_step + 1 < len(events),
        "rewards": rewards,
    }


def apply_transition(machine: dict, state: int, counters: list[int], event: str | None):
    for transition in machine["transitions"]:
        if transition["from"] != state:
            continue
        guard = transition["guard"]
        if guard["event"] != event:
            continue
        if not all(counter_matches(test, value) for test, value in zip(guard["counters"], counters)):
            continue
        next_counters = [value + delta for value, delta in zip(counters, transition["deltas"])]
        if any(value < 0 for value in next_counters):
            return "underflow"
        return (
            transition["to"],
            next_counters,
            normalize_reward(transition["reward"]),
            transition["terminal"],
        )
    return None


def counter_matches(test: str, value: int) -> bool:
    return test == "any" or (test == "zero" and value == 0) or (test == "non_zero" and value > 0)


def normalize_reward(reward):
    if isinstance(reward, str):
        return reward
    if "dense" in reward:
        return {"dense": reward["dense"]}
    return reward


def compare(benchmark: str, split: str, case: dict, result: dict) -> list[str]:
    failures: list[str] = []
    prefix = f"{benchmark} {split} {case['name']}"
    if result["accepted"] != case["expect_accept"]:
        failures.append(f"{prefix}: acceptance mismatch")
    if result["failed"] != case["expect_fail"]:
        failures.append(f"{prefix}: failure mismatch")
    if result["undefined"]:
        failures.append(f"{prefix}: undefined transitions {result['undefined']}")
    if result["underflows"]:
        failures.append(f"{prefix}: counter underflows {result['underflows']}")
    if result["early_terminal"]:
        failures.append(f"{prefix}: early terminal")
    expected_rewards = [normalize_reward(reward) for reward in case["expected_rewards"]]
    if result["rewards"] != expected_rewards:
        failures.append(f"{prefix}: reward mismatch")
    return failures


if __name__ == "__main__":
    main()
