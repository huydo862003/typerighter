---
_label: "Getting Started"
_icon: icon.rocket
description: "Scaffold a project, write your first typed document, and deploy a static site in minutes."
---

## 1. Scaffold a project

No global install needed. Run this in an empty directory:

```sh
mkdir my-site && cd my-site
npx typerighter init
npm install
```

The CLI prompts for a project name, site title, description, and origin URL. It then offers to install dependencies and set up your editor - say yes to both.

You get a ready-to-run project:

```
my-site/
  typedown.yaml     # project config
  vault/
    _types/         # schema definitions
      Article.td
      Note.td
    notes/          # a sample section
      index.td
      getting-started.td
      core-concepts.td
    index.td        # home page
    components.td   # component demos
  package.json
```

## 2. Start the dev server

```sh
npm run dev
```

Open `http://localhost:8686`. Your site is live with sidebar navigation, search, and syntax highlighting.

![Scaffold home page with sidebar, file structure, and commands table](assets/initial-page.png)

## 3. Write your first document

Open `vault/notes/getting-started.td`. Each `.td` file has two parts:
- **Frontmatter** (between `---` markers) holds structured, type-checked data
- **Body** (after the closing `---`) holds markdown prose

The `_type` field connects the file to a schema that declares which fields are valid:

```yaml{title=vault/notes/getting-started.td}
---
_type: Note
title: "Getting started"
description: "A quick tour of typedown basics"
tags:
  - "intro"
author: "You"
---

This file uses `_type: Note`, defined in `_types/Note.td`.
Try changing `author` to a number - the editor will flag it.
```

Save and see the result at `http://localhost:8686/notes/getting-started`:

![Getting started page showing typed frontmatter and body](assets/hello-page.png)

Edits appear instantly in the browser without a full reload.

## 4. Set up your editor

If you skipped editor setup during `init`:

```sh
npx typerighter setup-editor
```

This detects installed editors and configures the LSP, tree-sitter, and `.td` file type. Neovim, VS Code, and Zed are supported. See [Editor setup](01-editor-setup) for manual instructions.

With the LSP running, you get:
- Autocompletion for field names, types, and file paths
- Inline type errors as you type
- Go-to-definition, find references, and rename across the vault

## What comes next

- [Flashcards](03-flashcards) - built-in flashcards and spaced repetition decks
- [Typedown syntax](../02-typedown-syntax/index) - schemas, frontmatter, markdown, and expressions
- [Custom components](../02-typedown-syntax/05-custom-components) - flashcards, decks, grids, and the knowledge graph
- [CLI reference](02-cli) - all commands and options
