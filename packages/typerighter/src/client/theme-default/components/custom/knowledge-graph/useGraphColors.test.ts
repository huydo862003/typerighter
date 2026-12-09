import {
  describe, expect, it,
} from 'vitest';
import {
  getSchemaColor,
} from './useGraphColors';

describe('getSchemaColor', () => {
  it('should return default color for undefined schema', () => {
    expect(getSchemaColor(undefined)).toBe('#6B655C');
  });

  it('should return consistent color for the same schema', () => {
    const first = getSchemaColor('Task');
    const second = getSchemaColor('Task');

    expect(first).toBe(second);
  });

  it('should return different colors for different schemas', () => {
    const task = getSchemaColor('ColorTestA');
    const person = getSchemaColor('ColorTestB');

    expect(task).not.toBe(person);
  });

  it('should return a hex color string', () => {
    const color = getSchemaColor('ColorTestC');

    expect(color).toMatch(/^#[0-9A-Fa-f]{6}$/);
  });
});
