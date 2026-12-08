import {
  describe, expect, it,
} from 'vitest';
import {
  resolveFrefPath,
} from './path';

describe('resolveFrefPath', () => {
  it('should resolve absolute path from vault root', () => {
    expect(resolveFrefPath('/flashcards', 'notes/chapter-1')).toBe('flashcards');
  });

  it('should resolve current-directory relative path', () => {
    expect(resolveFrefPath('./assets/photo.png', 'notes/chapter-1')).toBe('notes/chapter-1/assets/photo.png');
  });

  it('should resolve parent-directory relative path', () => {
    expect(resolveFrefPath('../images/logo.png', 'notes/chapter-1')).toBe('notes/images/logo.png');
  });

  it('should resolve bare path relative to current directory', () => {
    expect(resolveFrefPath('flashcards', 'notes/chapter-1')).toBe('notes/chapter-1/flashcards');
  });

  it('should resolve multiple parent-directory traversals', () => {
    expect(resolveFrefPath('../../other', 'a/b/c')).toBe('a/other');
  });

  it('should resolve relative path when base directory is empty', () => {
    expect(resolveFrefPath('./sub', '')).toBe('sub');
  });

  it('should strip leading slash from root-anchored paths', () => {
    expect(resolveFrefPath('/a/b/c', 'x/y')).toBe('a/b/c');
  });
});
