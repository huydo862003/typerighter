import {
  describe, it, expect,
} from 'vitest';
import {
  extractFrontmatterBuiltinFields,
} from './frontmatter';

describe('extractFrontmatterBuiltinFields', () => {
  it('should return no fields when frontmatter is absent', () => {
    expect(extractFrontmatterBuiltinFields('Hello world')).toBeUndefined();
  });

  it('should return no fields for unclosed frontmatter', () => {
    expect(extractFrontmatterBuiltinFields('---\nfoo: bar\n')).toBeUndefined();
  });

  it('should enable all visibility flags by default', () => {
    const result = extractFrontmatterBuiltinFields('---\n_type: Person\n---\n');

    expect(result).toEqual({
      label: undefined,
      showInSidebar: true,
      showInSearch: true,
      crawlable: true,
    });
  });

  it('should extract custom label field', () => {
    const result = extractFrontmatterBuiltinFields('---\n_label: "Hello"\n---\n');

    expect(result?.label).toBe('Hello');
  });

  it('should respect disabled show_in_sidebar flag', () => {
    const source = `---
_ssg:
  show_in_sidebar: false
---
`;
    const result = extractFrontmatterBuiltinFields(source);

    expect(result?.showInSidebar).toBe(false);
    expect(result?.showInSearch).toBe(true);
    expect(result?.crawlable).toBe(true);
  });

  it('should respect disabled show_in_search flag', () => {
    const source = `---
_ssg:
  show_in_search: false
---
`;
    const result = extractFrontmatterBuiltinFields(source);

    expect(result?.showInSidebar).toBe(true);
    expect(result?.showInSearch).toBe(false);
    expect(result?.crawlable).toBe(true);
  });

  it('should respect disabled crawlable flag', () => {
    const source = `---
_ssg:
  crawlable: false
---
`;
    const result = extractFrontmatterBuiltinFields(source);

    expect(result?.showInSidebar).toBe(true);
    expect(result?.showInSearch).toBe(true);
    expect(result?.crawlable).toBe(false);
  });

  it('should parse multiple _ssg flags together', () => {
    const source = `---
_type: Person
_ssg:
  show_in_sidebar: false
  show_in_search: false
  crawlable: false
name: "Alice"
---
`;
    const result = extractFrontmatterBuiltinFields(source);

    expect(result?.showInSidebar).toBe(false);
    expect(result?.showInSearch).toBe(false);
    expect(result?.crawlable).toBe(false);
  });

  it('should parse _ssg fields alongside other frontmatter fields', () => {
    const source = `---
_type: Person
_label: "Test Page"
_ssg:
  show_in_search: false
name: "Alice"
---
`;
    const result = extractFrontmatterBuiltinFields(source);

    expect(result?.label).toBe('Test Page');
    expect(result?.showInSearch).toBe(false);
    expect(result?.showInSidebar).toBe(true);
    expect(result?.crawlable).toBe(true);
  });

  it('should ignore indented fields outside _ssg block', () => {
    const source = `---
_meta:
  title: "My Title"
_ssg:
  crawlable: false
---
`;
    const result = extractFrontmatterBuiltinFields(source);

    expect(result?.crawlable).toBe(false);
    expect(result?.showInSidebar).toBe(true);
  });
});
