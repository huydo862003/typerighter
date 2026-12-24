
A sample vault that tracks **people**, **projects**, and **tasks**
across a development team. Each person, project, and task is a typed
document with schema validation, file references, and computed fields.

See the [Navigation Guide](navigation) for keyboard shortcuts and tips.

[[[directory-index]]]

## People

- [Alice Chen](people/alice) - backend developer, leading the website redesign
- [Bob Martinez](people/bob) - frontend developer and UI specialist
- [Carol Park](people/carol) - full-stack developer and DevOps lead

## Projects

- [Website Redesign](projects/website-redesign) - overhaul the public site with a new design system
- [Mobile App](projects/mobile-app) - build a companion mobile application

## Tasks

| Task | Priority | Status |
|------|----------|--------|
| [Design mockups](tasks/design-mockups) | High | Done |
| [Implement auth](tasks/implement-auth) | High | In progress |
| [Write tests](tasks/write-tests) | Medium | Todo |
| [Setup CI](tasks/setup-ci) | Medium | Todo |

## Indented Table

  | Name | Role |
  | ---- | ---- |
  | Alice | Backend |
  | Bob | Frontend |

## Table in List

- Team overview
  | Name | Role |
  | ---- | ---- |
  | Alice | Backend |
  | Bob | Frontend |
- Another item

## TOC: Special Characters

### Version v1.2.3

### Using `git push --force`

### Key: Value Pairs

### C++ and C#

### node.js vs Deno

## Wiki Links

Wiki links connect pages by name instead of path:

- [[alice]] is a backend developer
- [[bob]] works on the frontend
- [[website-redesign]] is the main project
- [[design-mockups]] is a high-priority task

You can also link to specific headings: [[alice#Skills]] or use display text: [[carol|Carol Park]].

A link to a non-existent page like [[missing-page]] renders as broken.

## Formatting

==Highlighted text== stands out visually. %%This comment is hidden from the rendered page.%%

This paragraph has a footnote[^1] and another[^setup].

[^1]: Footnotes appear at the bottom of the page with backrefs
[^setup]: See the [setup guide](tasks/setup-ci) for CI configuration

## Callouts

> [!note]
> This is an Obsidian-style callout rendered natively

> [!tip] Pro tip
> You can add a custom title after the callout type

## Emoji

Use `:shortcode:` syntax to insert emoji inline. Known shortcodes render as Unicode; unknown ones are preserved as-is.

- Status: :check: Done &nbsp; :alert: Blocked &nbsp; :loading: In progress &nbsp; :sparkles: New
- People: :user: Alice &nbsp; :users: Team &nbsp; :crown: Lead
- Priority: :star: High &nbsp; :bookmark: Normal &nbsp; :flag: Flagged

Inline in text: "Shipped :rocket: the new API - :tada: it works!"

Unknown shortcode passes through: `:nonexistent:` -> `:nonexistent:`

See [Emoji Reference](emoji-reference) for the full list of shortcodes.

## Knowledge Graph

[[[knowledge-graph]]]

## Reference-Style Links

See [Reference-Style Links][ref-links] for an example of full and collapsed reference links.

[ref-links]: reference-links.td
