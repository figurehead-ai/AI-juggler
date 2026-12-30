# How we make Bot better

> Set by the maintainer, 2026-12-30 (D-204). Read this before any work on Bot. It explains the [golden rule](bot-north-star.md#the-golden-rule): no deterministic functionality ever decides how Bot thinks.

## The strategy

A question, a prompt or a piece of work comes in. We recognize **what it is about**, by meaning. Then we search **everything Bot has**, semantically and through the graphs, and give the model the part that bears on it. The model does the rest.

What we search, every time:

- **memory:** what the user told Bot, and what Bot has seen;
- **the world model:** projects, sessions, accounts, apps, tasks and how they connect;
- **reasoning questions:** what is worth asking about the things that were found;
- **guidelines:** how to behave and how to format this kind of answer;
- **data:** the live state of each thing, read now.

The **tools** we give the model can do all of the same: search by meaning, walk the graph, and read the data. When the model wants more, it can get it.

## The only knobs

| Knob | What we tune |
|---|---|
| **Context** | It is the right context, very targeted, and there at the right time |
| **Guidelines** | They say how to behave and how to format, and come when they apply. They guide the model. They are never enforced by code |
| **Tools** | They reach everything Bot knows, by meaning and through the graph |

There are no other knobs. Changing, blocking or policing what the model answers is a hack and a shortcut. There are billions of possible answers, and no set of rules can cover them.

## The order of work

1. **Build all of the architecture.** Every designed part is in, and all the smart context that is needed and available is really retrieved. The debug log shows it, question by question.
2. **Give the right guidelines at the right time.** They are found by meaning, like everything else, not all sent every time.
3. **Then the answer is up to the model.** If everything above is right and the answers still aren't perfect, that's fine. We release, and optimize much later.

## When an answer is wrong

Read the whole request and the log, and ask in this order:

1. Did we recognize what the question was about?
2. Was everything Bot knows about it found?
3. Did it reach the model, clear and true, without noise around it?
4. Did the right reasoning questions and guidelines come with it?
5. Could the model get what was missing with a tool?

Fix the first one that is a no, in the engine, so every question gains from it. If all five are a yes, it is the model's limit. Leave it.

## Checking and validating

**Only during testing.** Testing tells us which knob to turn. It never becomes part of the engine, and nothing in the app checks an answer before the user sees it. In testing, people and AI models judge an answer by reasoning over it and its log.

## Every model, made better than it is

Users have different computers, so some will run stronger models and some weaker ones. Our job is to give each of them the best we can, and to make every model better than it is by default. The strategy above is how. It is the same for all of them. A smaller model gets less room, so its context has to be even better targeted.

## Before you build anything for Bot

- Does it give the model something better to think with, or does it think for the model? If it thinks for the model, don't build it.
- Which knob does it turn?
- Which other questions get better from it? If only one does, it isn't the right fix.
