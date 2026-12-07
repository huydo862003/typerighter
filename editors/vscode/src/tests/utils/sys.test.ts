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

suite('utils/sys', () => {
  let testDirectory: string;

  setup(() => {
    testDirectory = mkdtempSync(path.join(tmpdir(), 'typedown-test-sys-'));
  });

  teardown(() => {
    rmSync(testDirectory, {
      recursive: true,
      force: true,
    });
  });

  suite('detectPackageManager', () => {
    test('returns npm when no lockfile exists', () => {
      strictEqual(detectPackageManager(testDirectory), 'npm');
    });

    test('detects pnpm from lockfile', () => {
      writeFileSync(path.join(testDirectory, 'pnpm-lock.yaml'), '');
      strictEqual(detectPackageManager(testDirectory), 'pnpm');
    });

    test('detects yarn from lockfile', () => {
      writeFileSync(path.join(testDirectory, 'yarn.lock'), '');
      strictEqual(detectPackageManager(testDirectory), 'yarn');
    });

    test('detects bun from lockfile', () => {
      writeFileSync(path.join(testDirectory, 'bun.lock'), '');
      strictEqual(detectPackageManager(testDirectory), 'bun');
    });
  });

  suite('findProjectRoot', () => {
    test('finds root by walking up', () => {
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

    test('returns undefined when no marker found', () => {
      const filePath = path.join(testDirectory, 'test.td');

      writeFileSync(filePath, '');

      const result = findProjectRoot(filePath, ['nonexistent.marker']);

      strictEqual(result, undefined);
    });
  });
});
