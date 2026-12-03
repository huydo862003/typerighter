import {
  basename, dirname, join,
} from 'node:path/posix';
import {
  normalize,
} from '../utils';

// Convert a vault-relative file path (e.g. "tasks/setup-ci.td") to a page URL ("/tasks/setup-ci")
export function getTdContentUrl (relativePath: string): string {
  const normalized = normalize(relativePath);

  // Strip vault/ prefix if present
  const withoutVault = normalized.startsWith('vault/')
    ? normalized.slice('vault/'.length)
    : normalized;

  const name = basename(withoutVault, '.td');
  const directory = dirname(withoutVault);

  if (directory === '.') return `/${name}`;

  return `/${join(directory, name)}`;
}
