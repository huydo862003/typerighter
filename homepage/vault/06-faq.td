---
_label: "FAQ"
_icon: icon.info
description: "Common questions about Typedown: how it compares to Obsidian and Notion, schema setup, typed file references, deployment, and editor support for Neovim, VS Code, and Zed."
---

## Can I use my existing markdown files?

Yes. Rename `.md` to `.td` and they work immediately. Standard markdown is fully supported. Typedown adds string interpolation (`${...}`), callout blocks (`:::`), math (`$`/`$$`), wiki links (`[[Note]]`), and container shorthands (`[[[toc]]]`) on top.

## Do I need schemas?

No. Files without `_type` are treated as untyped documents. Add schemas when you want autocompletion, validation, and typed references.

## How is this different from Obsidian?

- Obsidian uses untyped `[[wiki links]]`. Typedown uses `fref` with schema-typed edges - the type checker ensures a Task's `assignee` points to a Person, not another Task
- Typedown runs as an LSP inside your existing editor. Obsidian is a standalone app
- Both store content as plain files in git. See the [comparison table](index#how-it-compares)

## How is this different from Notion?

Notion stores data in a proprietary cloud. Typedown stores plain `.td` files on disk in git. Notion has collaboration and a polished web UI. Typedown has a type system, an LSP, and a static site generator.

## Does it work offline?

Yes, everything runs locally. No internet connection needed.

## What happens when I rename a file?

Use your editor's rename command (`F2` in VS Code, `<leader>rn` in Neovim). The LSP updates the file path and every `fref` pointing to it across the vault.

## Can I use it for a blog?

Yes. Define a `Post` schema with title, date, tags, and author. Each post is a `.td` file. The SSG produces a searchable site with sidebar navigation and prev/next links.

## How do I deploy?

`npm run build` produces a static site in `dist/`. Deploy to GitHub Pages, Netlify, Vercel, Cloudflare Pages, or any file host.

## What markdown features are not supported?

- Raw HTML tags - use callout blocks (`:::`) or components (`[[[name]]]`) instead
- Indentation-based code blocks - use fenced blocks (triple backticks)
- Footnotes
- Obsidian embeds (`![[file]]`) - use `fref` instead

## Where do I report bugs?

[GitHub Issues](https://github.com/huydo862003/typerighter/issues) for bugs. [Discussions](https://github.com/huydo862003/typerighter/discussions) for questions.
