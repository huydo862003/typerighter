import fs from 'node:fs';
import {
  fileURLToPath,
} from 'node:url';
import path from 'node:path';
import {
  normalizePath, type Plugin, type ViteDevServer,
} from 'vite';
import type {
  TdComponentEntry,
} from '@typerighter/rpc-client';
import {
  resolveUserComponents,
  createComponentChecker,
  type UserComponent,
} from '@/node/lib/component/resolver';
import {
  buildContractWithChecker,
} from '@/node/lib/component/schema';
import type {
  PluginContext,
} from '@/node/lib/plugin-context';

const CONTRACT_PATH = '.typedown/components.json';

export function componentContractPlugin (
  getContext: () => PluginContext | undefined,
): Plugin {
  return {
    name: 'vite-plugin-typedown-component-contract',

    async buildStart () {
      const context = getContext();

      if (!context) return;

      const vaultContext = await context.getVaultContext();
      const config = await vaultContext.getConfig();
      const components = await resolveUserComponents(
        config.components,
        context.root,
      );

      writeContract(context.root, components);
    },

    configureServer (server) {
      const context = getContext();

      if (!context) return;

      context
        .getVaultContext()
        .then(async (vaultContext) => {
          const config = await vaultContext.getConfig();
          const components = await resolveUserComponents(
            config.components,
            context.root,
          );

          writeContract(context.root, components);
          addWatcher(server, config.components, context.root);
        })
        .catch(() => { });
    },
  };
}

function addWatcher (
  server: ViteDevServer,
  entries: TdComponentEntry[],
  projectRoot: string,
): void {
  // Absolute paths for explicit component files
  const explicitPaths = new Set(
    entries
      .filter(
        (
          entry,
        ): entry is Extract<
          typeof entry,
          {
            kind: 'explicit';
          }
        > => entry.kind === 'explicit',
      )
      .map((entry) => normalizePath(path.resolve(projectRoot, entry.source))),
  );

  // Absolute paths for component directories
  const watchedDirs = new Set(
    entries
      .filter(
        (
          entry,
        ): entry is Extract<
          typeof entry,
          {
            kind: 'dir';
          }
        > => entry.kind === 'dir',
      )
      .map((entry) => normalizePath(path.resolve(projectRoot, entry.path))),
  );

  for (const directory of watchedDirs) {
    server.watcher.add(directory);
  }

  const onChange = (file: string) => {
    if (!isComponentFile(file, explicitPaths, watchedDirs)) return;

    server.config.logger.info(
      '[typedown] component changed, rebuilding contract...',
    );

    // Re-resolve to pick up any added/removed files in dir entries
    resolveUserComponents(entries, projectRoot)
      .then((components) => writeContract(projectRoot, components))
      .catch(() => { });
  };

  server.watcher.on('change', onChange);
  server.watcher.on('add', onChange);
  server.watcher.on('unlink', onChange);
}

function isComponentFile (
  file: string,
  explicitPaths: Set<string>,
  watchedDirs: Set<string>,
): boolean {
  if (!file.endsWith('.vue')) return false;

  const normalized = normalizePath(file);

  if (explicitPaths.has(normalized)) return true;

  for (const directory of watchedDirs) {
    if (normalized.startsWith(directory + '/')) return true;
  }

  return false;
}

// Read builtin-components.json bundled alongside this plugin in dist/
// Source paths in the JSON are relative to the typerighter package root; rewrite them to
// typerighter/... so they aren't misinterpreted as relative to the consumer project
function loadBuiltinContract (): Record<string, unknown> {
  try {
    const distDirectory = path.dirname(fileURLToPath(import.meta.url));
    const contractPath = path.resolve(distDirectory, 'builtin-components.json');
    const raw = JSON.parse(fs.readFileSync(contractPath, 'utf-8')) as Record<
      string,
      unknown
    >;

    for (const _entry of Object.values(raw)) {
      if (_entry !== null && typeof _entry === 'object' && 'source' in _entry) {
        const entry = _entry as Record<string, unknown>;

        if (typeof entry.source === 'string' && entry.source.startsWith('./')) {
          entry.source = `typerighter/${entry.source.slice('./'.length)}`;
        }
      }
    }

    return raw;
  } catch {
    return {};
  }
}

const BUILTIN_CONTRACT = loadBuiltinContract();

function writeContract (projectRoot: string, components: UserComponent[]): void {
  const hasBuiltins = 0 < Object.keys(BUILTIN_CONTRACT).length;

  // Skip when neither builtins nor user components exist
  if (!hasBuiltins && components.length === 0) return;

  const userContract =
    0 < components.length
      ? buildContractWithChecker(
        components,
        projectRoot,
        createComponentChecker(projectRoot),
      )
      : {};
  // User entries win over builtins on name collision
  const contract = {
    ...BUILTIN_CONTRACT,
    ...userContract,
  };
  const outputPath = path.join(projectRoot, CONTRACT_PATH);

  fs.mkdirSync(path.dirname(outputPath), {
    recursive: true,
  });
  fs.writeFileSync(outputPath, JSON.stringify(contract, null, 2));
}
