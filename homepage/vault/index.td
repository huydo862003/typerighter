---
_meta:
  title: "Typedown - Typed Knowledge Graph with Language Services and Static Site Generator"
  description: "A typed knowledge graph for plain markdown files. Define schemas, type-check frontmatter, traverse typed links, and publish as a static site. LSP for Neovim, VS Code, and Zed."
---

Typedown turns plain `.td` files into a **typed knowledge graph** with schema validation, language services, and a built-in static site generator.

- Write notes in your favorite editor (Neovim, VS Code, Zed)
- Define schemas to give your notes structure
- Link documents into a traversable graph
- Export a searchable website with one command

::: note
Your notes stay as plain `.td` files in git. No lock-in, no platform, no migration needed to stop using it.
:::

::: tip Quick start
```sh
npx typerighter init    # scaffold a project
npm install             # install dependencies
npm run dev             # start dev server at localhost:8686
```
See [Getting started](01-getting-started/index) for a full walkthrough.
:::

## How it works

Each `.td` file is a node in a knowledge graph. Schemas define the shape of each node, and `fref` creates typed edges between them:

```
                      Vault (graph)
          ┌──────────────┴──────────────┐
          │                             │
     ┌────┴────┐                   ┌────┴────┐
     │  alice  │  ───assignee───▶  │  task-1 │
     │ (Person)│                   │  (Task) │
     └─────────┘                   └────┬────┘
                                        │
                                   milestone
                                        │
                                   ┌────▼────┐
                                   │ launch  │
                                   │(Mstone) │
                                   └─────────┘

     Nodes  = .td files
     Types  = schemas in _types/
     Edges  = fref("/path/to/file.td")
```

## What a vault looks like

A schema defines what fields a document type has:

```yaml{title="vault/_types/Person.td"}
---
_type: schema
properties:
  name:
    type: string
  role:
    type: 'developer' | 'designer' | 'manager'
  email:
    type: string?
---
```

A content file uses `_type` to conform to a schema. Its frontmatter is type-checked and it can have a full markdown body:

```yaml{title="vault/people/alice.td"}
---
_type: Person
name: "Alice Chen"
role: "developer"
email: "alice@example.com"
---

Alice is a backend developer focused on authentication systems.
```

Link files together with `fref` and traverse the graph:

```yaml{title="vault/tasks/task-1.td"}
---
_type: Task
title: "Implement auth"
assignee: fref("./people/alice.td")
---

Assigned to ${self.assignee.name}.
```

## What you get

**In your editor**
- Autocompletion for schema fields, types, and file references
- Type checking with inline error diagnostics
- Go-to-definition, find references, and semantic rename

**On your site**
- Static site generation with search, sidebar, and syntax highlighting
- Math rendering, Mermaid/D2 diagrams, and callout blocks
- Flashcard decks with spaced repetition for active recall
- Interactive knowledge graph (`Ctrl+G` from any page)

![Scaffold home page with sidebar navigation, file structure, and commands table](01-getting-started/assets/initial-page.png)

[[[knowledge-graph]]]

## How it compares

| | Typedown | Notion | Obsidian | MDX / Contentlayer |
| --- | --- | --- | --- | --- |
| **Data model** | Typed graph (schemas + fref) | Relational databases | Link graph (untyped) | Frontmatter (unvalidated) |
| **Type checking** | Yes, inline in editor | No | No | Build-time only (Zod) |
| **Autocompletion** | Schema fields, types, frefs | Database properties | Wiki links | None |
| **Storage** | Plain `.td` files in git | Cloud (proprietary) | Plain `.md` files in git | Plain `.mdx` files in git |
| **Relations** | `fref` with type-checked traversal | Relation properties | `[[wiki links]]` (untyped) | Manual imports |
| **Site generation** | Built-in SSG | Notion pages | Requires plugin (Quartz, etc.) | Requires framework (Next, Astro) |

Typedown is a good fit when you want the flexibility of plain files with the structure of a database.

## Learn more

- [Getting started](01-getting-started/index) - scaffold, write, and deploy in minutes
- [Typedown syntax](02-typedown-syntax/index) - schemas, frontmatter, markdown, and components
- [Custom theming](03-custom-theming/01-custom-theming) - layout slots, custom components, and full theme replacement
- [FAQ](06-faq) - common questions and comparisons

[Changelog](https://github.com/huydo862003/typerighter/blob/main/CHANGELOG.md) | [GitHub](https://github.com/huydo862003/typerighter) | [Issues](https://github.com/huydo862003/typerighter/issues) | [Discussions](https://github.com/huydo862003/typerighter/discussions)
