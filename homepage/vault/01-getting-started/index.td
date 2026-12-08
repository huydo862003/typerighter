---
_label: "Getting Started"
_icon: icon.rocket
description: "Scaffold a typed knowledge graph vault, install editor plugins for Neovim, VS Code, or Zed, and deploy a searchable static site in minutes."
---

Get from zero to a running site in under five minutes.

## 1. Scaffold a project

No global install needed. Run this in an empty directory:

```sh
mkdir my-site && cd my-site
npx typerighter init
npm install
```

The CLI prompts for a project name, site title, and description. It generates a starter vault with sample schemas and pages.

You get a ready-to-run project:

```
my-site/
  typedown.yaml     # project config
  vault/
    _types/         # schema definitions
      Article.td
      Note.td
    notes/          # a sample section
      index.td      # shows as "Overview" in the sidebar
      getting-started.td
      core-concepts.td
    index.td        # site home page
    components.td   # component demos
  package.json
```

- Every folder can have an `index.td` that serves as its landing page
- It appears as "Overview" at the top of the folder in the sidebar
- If a folder has no `index.td`, one is generated automatically with a directory listing of its children

## 2. Start the dev server

Launch the development server:

```sh
npm run dev
```

Open `http://localhost:8686`. Your site is live with sidebar navigation, search, and syntax highlighting.

![Scaffold home page with sidebar, file structure, and commands table](assets/initial-page.png)

Edits to any `.td` file are reflected in the browser instantly without a full page reload.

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
```

The `_type: Note` line connects this file to the schema in `_types/Note.td`. Try changing `author` to a number and the editor will flag it as a type error.

Save and see the result at `http://localhost:8686/notes/getting-started`:

![Getting started page showing typed frontmatter and body](assets/hello-page.png)

## Next steps

For autocompletion, inline type errors, and go-to-definition, [set up your editor](01-editor-setup). Extensions are available for VS Code, Neovim, and Zed.

- [Typedown syntax](../02-typedown-syntax/index) - schemas, frontmatter, and markdown
- [CLI reference](02-cli) - all commands and options
