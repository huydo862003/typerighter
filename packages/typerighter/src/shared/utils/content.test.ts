import {
  describe, it, expect,
} from 'vitest';
import type {
  ContentSummary,
} from '../types/content';
import {
  buildCascadeFilteredItems, buildContentTree, buildDirectoryListingMap, findCrumbLabel,
} from './content';

function item (filepath: string, ssg?: Partial<ContentSummary['ssg']>): ContentSummary {
  return {
    filepath,
    header: {},
    ssg: {
      showInSidebar: ssg?.showInSidebar ?? true,
      showInSearch: ssg?.showInSearch ?? true,
      crawlable: ssg?.crawlable ?? true,
    },
  };
}

describe('buildCascadeFilteredItems', () => {
  it('should keep all items when none are hidden', () => {
    const items = [
      item('people/index.td'),
      item('people/alice.td'),
      item('notes/note.td'),
    ];
    const result = buildCascadeFilteredItems(items);

    expect(result.map((item) => item.filepath)).toEqual([
      'people/index.td',
      'people/alice.td',
      'notes/note.td',
    ]);
  });

  it('should exclude individually hidden items', () => {
    const items = [
      item('people/index.td'),
      item('people/alice.td', {
        showInSidebar: false,
      }),
    ];
    const result = buildCascadeFilteredItems(items);

    expect(result.map((item) => item.filepath)).toEqual(['people/index.td']);
  });

  it('should filter items with showInSidebar disabled', () => {
    // After Rust cascade, children of hidden index already have showInSidebar: false
    const items = [
      item('root.td'),
      item('people/index.td', {
        showInSidebar: false,
      }),
      item('people/alice.td', {
        showInSidebar: false,
      }),
      item('people/bob.td', {
        showInSidebar: false,
      }),
    ];
    const result = buildCascadeFilteredItems(items);

    expect(result.map((item) => item.filepath)).toEqual(['root.td']);
  });
});

describe('buildDirectoryListingMap - visibility filtering', () => {
  it('should hide hidden entries inside a visible directory', () => {
    const items = [
      item('people/index.td'),
      item('people/alice.td'),
      item('people/secret.td', {
        showInSidebar: false,
      }),
    ];
    const tree = buildContentTree(items);
    const map = buildDirectoryListingMap(tree.entries, 'Site');
    const entries = map['/people']?.entries ?? [];
    const names = entries.map((entry) => entry.kind === 'file' ? entry.item.name : entry.sub.name);

    expect(names.some((name) => name.toLowerCase().includes('alice'))).toBe(true);
    expect(names.some((name) => name.toLowerCase().includes('secret'))).toBe(false);
  });

  it('should show all entries including hidden ones inside a hidden directory', () => {
    const items = [
      item('people/index.td', {
        showInSidebar: false,
      }),
      item('people/alice.td'),
      item('people/secret.td', {
        showInSidebar: false,
      }),
    ];
    const tree = buildContentTree(items);
    const map = buildDirectoryListingMap(tree.entries, 'Site');
    const entries = map['/people']?.entries ?? [];
    const names = entries.map((entry) => entry.kind === 'file' ? entry.item.name : entry.sub.name);

    expect(names.some((name) => name.toLowerCase().includes('alice'))).toBe(true);
    expect(names.some((name) => name.toLowerCase().includes('secret'))).toBe(true);
  });

  it('should treat directory without index as visible', () => {
    const items = [
      item('people/alice.td'),
      item('people/secret.td', {
        showInSidebar: false,
      }),
    ];
    const tree = buildContentTree(items);
    const map = buildDirectoryListingMap(tree.entries, 'Site');
    const entries = map['/people']?.entries ?? [];
    const names = entries.map((entry) => entry.kind === 'file' ? entry.item.name : entry.sub.name);

    expect(names.some((name) => name.toLowerCase().includes('alice'))).toBe(true);
    expect(names.some((name) => name.toLowerCase().includes('secret'))).toBe(false);
  });

  it('should exclude hidden subdirectories from visible root', () => {
    const items = [
      item('public/index.td'),
      item('public/page.td'),
      item('archive/index.td', {
        showInSidebar: false,
      }),
      item('archive/old.td'),
    ];
    const tree = buildContentTree(items);
    const map = buildDirectoryListingMap(tree.entries, 'Site');
    const rootEntries = map['/']?.entries ?? [];
    const rootNames = rootEntries.map((entry) => entry.kind === 'file' ? entry.item.name : entry.sub.name);

    expect(rootNames.some((name) => name.toLowerCase().includes('public'))).toBe(true);
    expect(rootNames.some((name) => name.toLowerCase().includes('archive'))).toBe(false);
  });

  it('should include all children in a hidden directory listing', () => {
    const items = [
      item('archive/index.td', {
        showInSidebar: false,
      }),
      item('archive/old-a.td'),
      item('archive/old-b.td', {
        showInSidebar: false,
      }),
    ];
    const tree = buildContentTree(items);
    const map = buildDirectoryListingMap(tree.entries, 'Site');
    const archiveEntries = map['/archive']?.entries ?? [];
    const names = archiveEntries.map((entry) => entry.kind === 'file' ? entry.item.name : entry.sub.name);

    expect(names.some((name) => name.toLowerCase().includes('old a'))).toBe(true);
    expect(names.some((name) => name.toLowerCase().includes('old b'))).toBe(true);
  });
});

function labeledItem (filepath: string, label: string): ContentSummary {
  return {
    filepath,
    label,
    header: {},
    ssg: {
      showInSidebar: true,
      showInSearch: true,
      crawlable: true,
    },
  };
}

describe('findCrumbLabel', () => {
  it('should return file label for leaf page', () => {
    const tree = buildContentTree([labeledItem('people/alice.td', 'Alice (Dev)')]);

    expect(findCrumbLabel(tree, [
      'people',
      'alice',
    ], 1)).toBe('Alice (Dev)');
  });

  it('should return directory index label for folder crumb', () => {
    const tree = buildContentTree([
      labeledItem('people/index.td', 'Team Members'),
      labeledItem('people/alice.td', 'Alice'),
    ]);

    expect(findCrumbLabel(tree, [
      'people',
      'alice',
    ], 0)).toBe('Team Members');
  });

  it('should fall back to unslugified name when leaf has no label', () => {
    const tree = buildContentTree([item('people/alice.td')]);

    expect(findCrumbLabel(tree, [
      'people',
      'alice',
    ], 1)).toBe('Alice');
  });

  it('should fall back to unslugified name for directory without index', () => {
    const tree = buildContentTree([item('people/alice.td')]);

    expect(findCrumbLabel(tree, [
      'people',
      'alice',
    ], 0)).toBe('People');
  });

  it('should resolve labels for deeply nested paths', () => {
    const tree = buildContentTree([labeledItem('a/b/c/page.td', 'Deep Page')]);

    expect(findCrumbLabel(tree, [
      'a',
      'b',
      'c',
      'page',
    ], 3)).toBe('Deep Page');
    expect(findCrumbLabel(tree, [
      'a',
      'b',
      'c',
      'page',
    ], 0)).toBe('A');
  });

  it('should fall back to unslugified name for nonexistent segment', () => {
    const tree = buildContentTree([item('people/alice.td')]);

    expect(findCrumbLabel(tree, [
      'missing',
      'page',
    ], 0)).toBe('Missing');
  });
});
