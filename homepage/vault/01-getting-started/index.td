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

## 5. Explore the site

The generated site ships with features you can use right away:

- Press `/` to search across all pages
- Press `Ctrl+G` (`Cmd+G` on macOS) to open the knowledge graph overlay
- Headings appear in a table of contents in the right sidebar
- All pages are listed in the left sidebar, organized by directory

## 6. Deploy

```sh
npm run build
```

The output goes to `dist/` - a self-contained static site. Deploy it to GitHub Pages, Netlify, Vercel, Cloudflare Pages, or any file host.

## 7. Add flashcards

Typedown has built-in flashcards for active recall. Add a `flashcard` container anywhere in a page:

```markdown{title=vault/biology/cell-structure.td}
## Cell membrane

The cell membrane controls what enters and leaves the cell.

:::flashcard
What is the main function of the cell membrane?

=== key
To control the movement of substances in and out of the cell
:::
```

Collect all flashcards in a folder into a reviewable deck:

```markdown{title=vault/biology/index.td}
[[[deck-set {name="Biology"}]]]
```

The deck uses spaced repetition (SM-2) to schedule reviews. Cards you get right appear less often. Progress saves across sessions.

## What comes next

- [Typedown syntax](../02-typedown-syntax/index) - schemas, frontmatter, markdown, and expressions
- [Custom components](../02-typedown-syntax/05-custom-components) - flashcards, decks, grids, and the knowledge graph
- [CLI reference](02-cli) - all commands and options
