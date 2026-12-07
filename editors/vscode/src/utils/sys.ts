import {
  existsSync,
} from 'node:fs';
import path from 'node:path';

// Detect which package manager the project uses
// Checks npm_config_user_agent first (set by npx/pnpm dlx), then lockfiles
export function detectPackageManager (root: string): string {
  const userAgent = process.env.npm_config_user_agent ?? '';
  const agentName = userAgent.split('/')[0];

  if (agentName === 'pnpm') return 'pnpm';
  if (agentName === 'yarn') return 'yarn';
  if (agentName === 'bun') return 'bun';
  if (agentName === 'deno') return 'deno';

  if (existsSync(path.join(root, 'pnpm-lock.yaml'))) return 'pnpm';
  if (existsSync(path.join(root, 'yarn.lock'))) return 'yarn';
  if (existsSync(path.join(root, 'bun.lock')) || existsSync(path.join(root, 'bun.lockb'))) return 'bun';
  if (existsSync(path.join(root, 'deno.lock'))) return 'deno';

  return 'npm';
}

// Walk up from a file path to find the nearest directory containing a marker file
export function findProjectRoot (startPath: string, markerFiles: string[]): string | undefined {
  let current = path.dirname(startPath);

  while (current !== path.dirname(current)) {
    for (const marker of markerFiles) {
      if (existsSync(path.join(current, marker))) {
        return current;
      }
    }
    current = path.dirname(current);
  }

  return undefined;
}
