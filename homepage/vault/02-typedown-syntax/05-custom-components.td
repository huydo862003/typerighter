---
_label: "Custom components"
_icon: icon.puzzle
description: "Built-in and user-defined Vue components in the markdown body: grid layouts, registration, contract files, and prop types."
---

When built-in markdown features are not enough, you can use Vue components directly inside your content. This is useful for interactive widgets, styled cards, data tables, or any UI that goes beyond static text. Custom components support two syntaxes: a container syntax that wraps content in a named block:

```markdown
::: component-name {prop="value"}
Content goes here.
:::
```

And a shorthand syntax for self-closing components:

```markdown
[[[component-name]]]
[[[component-name {prop="value"}]]]
```

The triple-bracket `[[[...]]]` shorthand is distinct from the double-bracket `[[...]]` wiki link syntax. Use `[[[name]]]` to insert a component; use `[[Note]]` to link to a page.

## Built-in components

These components are available without any configuration:

| Component | Description | Syntax |
| --------- | ----------- | ------ |
| `toc` | Table of contents for the current page | `[[[toc]]]` |
| `directory-index` | Index listing of the current directory's children | `[[[directory-index]]]` |
| `glossary-index` | Alphabetical glossary of all pages | `[[[glossary-index]]]` |
| `glossary-study` | Full-screen review overlay for glossary entries | used by `glossary-index` |
| `note` | Note callout | `::: note ... :::` |
| `tip` | Tip callout | `::: tip ... :::` |
| `warning` | Warning callout | `::: warning ... :::` |
| `danger` | Danger callout | `::: danger ... :::` |
| `info` | Info callout | `::: info ... :::` |
| `details` | Collapsible section with title | `::: details Title ... :::` |
| `grid` | Grid layout container | `::: grid{columns=3} ... :::` |
| `grid-cell` | Cell within a grid | `::: grid-cell ... :::` |
| `flashcard` | Flip card with question and answer sides | `::: flashcard ... :::` |
| `deck-set` | Aggregates flashcards for spaced repetition review | `[[[deck-set {name="My Deck"}]]]` |
| `knowledge-graph` | Interactive graph of vault pages and their links | `[[[knowledge-graph]]]` |

### Grid layout

The `grid` component creates a CSS grid layout. Nest `grid-cell` components inside to define each cell:

```markdown
:::grid{columns=3}
:::grid-cell
First column
:::
:::grid-cell
Second column
:::
:::grid-cell
Third column
:::
:::
```

:::grid{columns=3}
:::grid-cell
First column
:::
:::grid-cell
Second column
:::
:::grid-cell
Third column
:::
:::

Props:

| Prop | Type | Description |
| ---- | ---- | ----------- |
| `columns` | number | Number of equal columns |

`grid-cell` accepts `col-span` and `row-span` props to span multiple columns or rows:

```markdown
:::grid{columns=3}
:::grid-cell{col-span=2}
This cell spans two columns
:::
:::grid-cell
Normal cell
:::
:::
```

:::grid{columns=3}
:::grid-cell{col-span=2}
This cell spans two columns
:::
:::grid-cell
Normal cell
:::
:::

### Flashcard

The `flashcard` component creates a flip card with a question on the front and an answer on the back. Click or press Space to flip. The default slot holds the question, and the `key` slot holds the answer:

```markdown
:::flashcard
What is the capital of France?

=== key
Paris
:::
```

Props:

| Prop | Type | Description |
| ---- | ---- | ----------- |
| `question-label` | string | Caption above the question (default: "Question") |
| `key-label` | string | Caption above the answer (default: "Answer") |
| `revealed` | boolean | Start with the answer side showing |
| `disabled` | boolean | Disable flipping interaction |

### Deck set

Collects all flashcards in a folder into a reviewable deck with spaced repetition (SM-2). Progress is stored in IndexedDB.

```markdown
[[[deck-set {name="Biology"}]]]
```

Props:

| Prop | Type | Description |
| ---- | ---- | ----------- |
| `name` | string | Display name shown above the deck (required) |
| `folder` | string | Folder to scan. Same format as fref paths: `/abs`, `./rel`, `../rel`. Defaults to current directory |

See [Setting up flashcards](../01-getting-started/index#flashcards-and-spaced-repetition) for a walkthrough.

### Glossary index

Lists all pages in the current folder alphabetically, grouped by first letter.

You can add `show-review` to show a "Review all" button that opens each entry as a full-screen study overlay with progress tracking stored.

```markdown
[[[glossary-index]]]
[[[glossary-index {show-review}]]]
```

Props:

| Prop | Type | Description |
| ---- | ---- | ----------- |
| `mode` | `"informative" | "dense"` | Display mode: rows with excerpt and tags, or compact multi-column links |
| `show-review` | boolean | Show a "Review all" button that opens the study overlay |

### Knowledge graph

Renders your vault as an interactive graph. Nodes are colored by schema type and clickable.

```markdown
[[[knowledge-graph]]]
```

Pan by dragging, zoom with the scroll wheel, and click any node to navigate. You can also press `Ctrl+G` (`Cmd+G` on macOS) from any page to open the graph as a full-screen overlay.

## User-defined components

Beyond the built-in set, you can register your own Vue components for use in the markdown body. Registered components are available by their PascalCase name or its kebab-case equivalent.

::: note
Writing Vue components requires familiarity with [Vue.js](https://vuejs.org/). See [Custom Theming](../03-custom-theming/01-custom-theming) for the full theming guide.
:::

### Registering components

Declare components in `typedown.yaml` under `theme.components`. Each entry is either a folder path (scanned recursively for `.vue` files) or an explicit name-to-source mapping:

```yaml{title=typedown.yaml}
theme:
  components:
    - "./src/components"
    - { "Chart": "./src/Chart.vue" }
```

When multiple entries define the same name, the last one wins.

### Contract file

Typerighter auto-generates `.typedown/components.json` during each build, declaring each component's props so the LSP can warn on unknown components, missing required props, and unknown props in the markdown body.

```json{title=.typedown/components.json}
{
  "TdAlert": {
    "source": "./src/components/TdAlert.vue",
    "props": {
      "kind": { "type": "string", "required": false }
    }
  }
}
```

This file should be committed alongside your vault so the LSP can validate component usage without running a build first.

### Example

A `TdAlert` component registered in `typedown.yaml` can be used as a container block:

```markdown
:::td-alert{kind="info"}
This is an informational alert.
:::
```

The component receives `kind` as a prop and the inner markdown as a slot. Any markdown syntax works inside the container, including headings, lists, code blocks, and links.

### Prop types

The `type` field in the contract uses Typedown type names:

| Type | Example |
| ---- | ------- |
| `string` | `"type": "string"` |
| `number` | `"type": "number"` |
| `boolean` | `"type": "boolean"` |
| `date` | `"type": "date"` |
| list | `"type": "list[string]"` |
| dict | `"type": "dict[string, number]"` |
| union | `"type": "string | number"` |
| unknown | `"type": "any"` |

Required props are enforced: the LSP warns when a required prop is absent at a usage site.
