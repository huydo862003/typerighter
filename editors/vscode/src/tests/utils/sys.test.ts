import {
  strictEqual,
} from 'node:assert';
import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import {
  tmpdir,
} from 'node:os';
import path from 'node:path';
import {
  detectPackageManager,
  findProjectRoot,
} from '../../utils';

describe('utils/sys', () => {
  let testDirectory: string;

  beforeEach(() => {
    testDirectory = mkdtempSync(path.join(tmpdir(), 'typedown-test-sys-'));
  });

  afterEach(() => {
    rmSync(testDirectory, {
      recursive: true,
      force: true,
    });
  });

  describe('detectPackageManager', () => {
    it('should fall back to default package manager when no lockfile exists', () => {
      strictEqual(detectPackageManager(testDirectory), 'npm');
    });

    it('should detect package manager from pnpm lockfile', () => {
      writeFileSync(path.join(testDirectory, 'pnpm-lock.yaml'), '');
      strictEqual(detectPackageManager(testDirectory), 'pnpm');
    });

    it('should detect package manager from yarn lockfile', () => {
      writeFileSync(path.join(testDirectory, 'yarn.lock'), '');
      strictEqual(detectPackageManager(testDirectory), 'yarn');
    });

    it('should detect package manager from bun lockfile', () => {
      writeFileSync(path.join(testDirectory, 'bun.lock'), '');
      strictEqual(detectPackageManager(testDirectory), 'bun');
    });
  });

  describe('findProjectRoot', () => {
    it('should find project root by walking up directories', () => {
      const nested = path.join(testDirectory, 'a', 'b');

      mkdirSync(nested, {
        recursive: true,
      });
      writeFileSync(path.join(testDirectory, 'typedown.yaml'), '');

      const filePath = path.join(nested, 'test.td');

      writeFileSync(filePath, '');

      const result = findProjectRoot(filePath, ['typedown.yaml']);

      strictEqual(result, testDirectory);
    });

    it('should return no project root when marker is not found', () => {
      const filePath = path.join(testDirectory, 'test.td');

      writeFileSync(filePath, '');

      const result = findProjectRoot(filePath, ['nonexistent.marker']);

      strictEqual(result, undefined);
    });
  });
});
