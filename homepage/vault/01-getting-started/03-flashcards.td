---
_label: "Flashcards"
_icon: icon.layers
description: "Built-in flashcards and spaced repetition decks for active recall."
---

## Flashcards and spaced repetition

Typedown includes built-in flashcards so you can turn your notes into active-recall study material without leaving your vault. Place a `flashcard` container anywhere in a page - right next to the explanation it tests:

```markdown{title=vault/biology/cell-structure.td}
## Cell membrane

The cell membrane controls what enters and leaves the cell.

:::flashcard
What is the main function of the cell membrane?

=== key
To control the movement of substances in and out of the cell
:::
```

:::flashcard
What is the main function of the cell membrane?

=== key
To control the movement of substances in and out of the cell
:::

As you write your notes, you can drop in additional cards wherever a concept is worth reviewing later. Click any card to flip between the question and the answer:

:::flashcard
Which organelle generates most of the cell's ATP?

=== key
The mitochondrion
:::

:::flashcard
What is the difference between active and passive transport across a membrane?

=== key
Active transport requires energy (ATP) to move substances against their concentration gradient, while passive transport moves substances down their gradient without energy.
:::

## Review decks

Once you have flashcards scattered across a topic's notes, you can gather them into a single reviewable deck by adding a `deck-set` to an index page:

```markdown{title=vault/biology/index.td}
[[[deck-set {name="Biology"}]]]
```

[[[deck-set {name="Demo"}]]]

The deck uses spaced repetition (SM-2) to schedule your reviews automatically - cards you recall easily appear less often, while trickier ones come back sooner. Your progress is saved locally across sessions, so you can pick up right where you left off.

## Flashcard props

You can customize each `flashcard` container with optional attributes to control its labels, initial state, or deck membership:

| Prop | Type | Default | Description |
| ---- | ---- | ------- | ----------- |
| `id` | `string` | `undefined` | HTML `id` attribute |
| `revealed` | `boolean` | `false` | Start with the answer side showing |
| `disabled` | `boolean` | `false` | Disable flipping interaction |
| `questionLabel` | `string` | `"Question"` | Caption shown above the question |
| `keyLabel` | `string` | `"Answer"` | Caption shown above the answer |
| `deck` | `string | string[]` | `undefined` | Deck name(s) for grouping in a `deck-set` |

## Deck set props

Configure a `deck-set` component to name your study deck or point it at a specific folder of notes:

| Prop | Type | Default | Description |
| ---- | ---- | ------- | ----------- |
| `name` | `string` | _(required)_ | Display name shown above the deck set |
| `folder` | `string` | current folder | Folder to scan for flashcards (same format as `fref()` paths) |
