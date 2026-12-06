// Self-contained builtin contract builder
// No @/ aliases so vite.config.ts can import this directly
import fs from 'node:fs';
import path from 'node:path';
import {
  fileURLToPath,
} from 'node:url';
import {
  createCheckerByJson,
} from 'vue-component-meta';
import {
  buildContractWithChecker,
} from '../lib/component/schema';
import type {
  ContractEntry,
} from '../lib/component/schema';
import {
  pascalToKebab,
} from '../../shared/utils/format';

const __dirname = fileURLToPath(new URL('.', import.meta.url));
const PACKAGE_ROOT = path.resolve(__dirname, '../../..');
const CUSTOM_DIR = path.resolve(
  PACKAGE_ROOT,
  'src/client/theme-default/components/custom',
);

export function buildBuiltinContract (): Record<string, ContractEntry> {
  const checker = createCheckerByJson(PACKAGE_ROOT, {
    compilerOptions: {
      strict: true,
      jsx: 'preserve',
      jsxImportSource: 'vue',
    },
  });

  return buildContractWithChecker(
    discoverBuiltinComponents(),
    PACKAGE_ROOT,
    checker,
  );
}

// Auto-discover builtin components: Td*.vue files in custom/ and its immediate subdirectories
function discoverBuiltinComponents (): Array<{
  name: string;
  absolutePath: string;
}> {
  const dirs = [
    CUSTOM_DIR,
    ...fs
      .readdirSync(CUSTOM_DIR, {
        withFileTypes: true,
      })
      .filter((entry) => entry.isDirectory())
      .map((entry) => path.join(CUSTOM_DIR, entry.name)),
  ];

  return dirs.flatMap((directory) =>
    fs
      .readdirSync(directory)
      .filter((file) => file.startsWith('Td') && file.endsWith('.vue'))
      .map((file) => ({
        name: pascalToKebab(file.replace(/^Td/, '').replace(/\.vue$/, '')),
        absolutePath: path.join(directory, file),
      })));
}
