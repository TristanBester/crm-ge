Subject: CRM-GE — fitness function & DSL, a few paths forward


A short preamble on reward machines, since we haven't actually written one down together yet. A Counting Reward Machine is a finite automaton that watches a stream of labelled events from the environment and emits reward labels as it goes. It has a small set of states, one initial state, and a small set of integer counters. Transitions are guarded by (a) the input event (or epsilon, meaning "fire automatically when the guard holds") and (b) per-counter tests (is this counter zero, non-zero, or don't-care). When a transition fires it applies an integer delta to each counter, emits a reward label (none / completion / failure / or a named dense reward), and either continues, accepts, or fails. That's the whole object — the rest is bookkeeping. For our purposes the CRM is purely symbolic: there's no RL in the inner loop, we're just asking whether the machine recognises the task language and emits rewards at the right step.

**Fitness function**

We discussed two options:

1. *LLM-as-judge.* Hand the evolved CRM to an LLM and ask whether it's fit for purpose. Cheap to set up. My worry is that LLMs are noisy graders of small formal structures — exactly the resolution GE needs to climb. Two structurally near-identical machines might get scored very differently run-to-run, which would wreck the selection signal. It's also hard to defend in a write-up: "GE converged because the LLM thought this one looked better" is not a result.

2. *Trace-based fitness.* For each task, generate positive traces drawn from the target language and negative traces that are close-but-wrong (wrong order, off-by-one counts, forbidden symbols, prefixes). Run each through the evolved machine and score on: accept/reject correctness, reward-timing alignment against an oracle, behaviour on counter-zero, undefined transitions, and counter underflow. Add a small complexity penalty so GE doesn't reward bloat.

I went with (2) for the prototype. It's deterministic, the gradient is smooth (small structural edits to the CRM produce measurable score changes), and it's the kind of fitness we can actually point at in a paper. I think (1) might still be useful as a downstream sanity check on the winners, but not as the inner-loop signal.

If you have a reason to want (1) — e.g. tasks where we can't enumerate the language cleanly — say so and I'll think harder. For the eight publication benchmarks we discussed, the languages are small enough that (2) is straightforward.

**DSL**

Here's the data model I'd propose we lock in:

- finite states, one initial state
- finite integer counters with given initial values
- a list of transitions, each:
  - `from` state, `to` state
  - guard = (event | epsilon) × per-counter test in {zero, non-zero, any}
  - per-counter integer delta applied on firing
  - reward label in {none, completion, failure, dense(name)}
  - terminal kind in {continue, accept, fail}
- semantics: on each input event, fire one matching transition from the current state, then run epsilon transitions to a fixpoint; underflow on any counter is a failure

That's it. It lines up cleanly with PyCRM and with the symbolic fragment of the original CRM paper, and it's small enough that the GE grammar over it is tractable to write down.

**What would be most useful to you?**

I have a Rust prototype that implements the data model above, a simulator, oracle machines for the eight publication benchmarks (`A^n B^n`, `A^n B C^n`, OfficeWorld mail/coffee/deliver, PuckWorld sparse and dense, three warehouse variants), and the trace-based scoring. I want to be upfront: large parts of it were AI-generated and my understanding isn't uniformly deep. The data model and the simulator I'm confident in. The GE wiring is currently a placeholder — the "grammar" just selects among the hand-written oracles by name, it doesn't actually synthesize CRM structure, which is of course the thing we want GE to do.

Three ways I could hand this to you:

1. *Share the whole prototype.* You get the data model, simulator, oracles, fitness scoring, and a placeholder GE loop to tear out and replace with the real thing. Fastest start. Caveat: AI-generated in places, neither of us owns every line, and the GE side is going to be rewritten anyway.

2. *Share just a fixed DSL + simulator + benchmark cases as a library.* I formalise the data model above, ship the simulator and the trace cases behind a stable interface, and you build the GE side from scratch in whatever stack you actually want to use. Cleaner separation, slower start, but the contract between our halves is explicit.

3. *In between.* I ship (2) but also include the trace-based fitness function as a callable, so you don't have to re-derive the scoring rubric. You own everything GE-shaped.

My instinct is (3): a clean interface ages better than a shared prototype that neither of us fully owns, and the fitness rubric has enough fiddly bits (reward-timing alignment, complexity penalty weighting) that it's worth handing over as code rather than as prose. But (1) is fastest if you'd rather have something running end-to-end this week and iterate from there.

Let me know which you'd prefer and I'll have it across to you shortly.