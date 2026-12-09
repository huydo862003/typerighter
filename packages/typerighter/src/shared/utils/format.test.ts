import {
  describe, expect, it,
} from 'vitest';
import {
  kebabToPascal, parseNumericPrefix, snakeToKebab, unslugify,
} from './format';

describe('kebabToPascal', () => {
  it('should convert simple lowercase word to PascalCase', () => {
    expect(kebabToPascal('chart')).toBe('Chart');
  });

  it('should convert kebab-case string to PascalCase', () => {
    expect(kebabToPascal('video-embed')).toBe('VideoEmbed');
  });

  it('should convert multi-segment kebab-case string to PascalCase', () => {
    expect(kebabToPascal('my-custom-chart')).toBe('MyCustomChart');
  });

  it('should preserve already PascalCase string', () => {
    expect(kebabToPascal('MyChart')).toBe('MyChart');
  });

  it('should convert snake_case string to PascalCase', () => {
    expect(kebabToPascal('my_chart')).toBe('MyChart');
  });
});

describe('snakeToKebab', () => {
  it('should convert underscores to hyphens', () => {
    expect(snakeToKebab('layout_top')).toBe('layout-top');
  });

  it('should convert multi-segment snake_case to kebab-case', () => {
    expect(snakeToKebab('doc_content_after')).toBe('doc-content-after');
  });

  it('should preserve already kebab-case string', () => {
    expect(snakeToKebab('layout-top')).toBe('layout-top');
  });

  it('should return input unchanged when no underscores are present', () => {
    expect(snakeToKebab('sidebar')).toBe('sidebar');
  });
});

describe('parseNumericPrefix', () => {
  it('should extract numeric order and remaining slug', () => {
    expect(parseNumericPrefix('01-foundations')).toEqual({
      order: 1,
      rest: 'foundations',
    });
  });

  it('should extract multi-digit numeric order and remaining slug', () => {
    expect(parseNumericPrefix('10-advanced')).toEqual({
      order: 10,
      rest: 'advanced',
    });
  });

  it('should assign unbounded order when no numeric prefix is present', () => {
    expect(parseNumericPrefix('review')).toEqual({
      order: Infinity,
      rest: 'review',
    });
  });

  it('should extract numeric prefix separated by underscore', () => {
    expect(parseNumericPrefix('03_proofs')).toEqual({
      order: 3,
      rest: 'proofs',
    });
  });

  it('should preserve hyphens in remaining slug', () => {
    expect(parseNumericPrefix('02-type-theory')).toEqual({
      order: 2,
      rest: 'type-theory',
    });
  });
});

describe('unslugify', () => {
  it('should strip numeric prefix and capitalize result', () => {
    expect(unslugify('01-foundations')).toBe('Foundations');
  });

  it('should replace hyphens with spaces', () => {
    expect(unslugify('02-type-theory')).toBe('Type theory');
  });

  it('should capitalize slug without numeric prefix', () => {
    expect(unslugify('review')).toBe('Review');
  });

  it('should replace underscores with spaces', () => {
    expect(unslugify('my_deck')).toBe('My deck');
  });
});
