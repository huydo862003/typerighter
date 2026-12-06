import fs from 'node:fs';
import path from 'node:path';
import {
  RpcServer,
} from '@typerighter/rpc-server';
import {
  RpcClient,
} from '@typerighter/rpc-client';
import {
  TypedownVaultContext,
} from './vault-context';
import {
  TdLogger,
} from './logging/logger';

export interface PluginContext {
  root: string;
  logger: TdLogger;
  getVaultContext: () => Promise<TypedownVaultContext>;
  dispose: () => void;
}

export const CONFIG_FILE_NAMES = [
  'typedown.yaml',
  'typedown.yml',
];

export function createPluginContext (
  root: string,
  {
    verbose = false,
  }: {
    verbose?: boolean;
  } = {},
): PluginContext {
  const logger = new TdLogger(initializeLogFile(root));

  let vaultContext: TypedownVaultContext | undefined;
  let server: RpcServer | undefined;
  let client: RpcClient | undefined;
  let disposed = false;

  function onSignal () {
    logger.log('');
    dispose();
    process.exit(0);
  }

  function onExit () {
    dispose();
  }

  // 3. Lazy-initialize the RPC server, client, and markdown renderer
  async function getVaultContext (): Promise<TypedownVaultContext> {
    if (vaultContext) return vaultContext;

    process.on('SIGINT', onSignal);
    process.on('SIGTERM', onSignal);

    server = new RpcServer({
      root,
      verbose,
    });

    // Write RPC server stderr to log file
    server.on('stderr', (line: string) => {
      logger.writeToFile('RPC', line);
    });

    // Show friendly error on unexpected crash
    server.on('close', (code: number | null) => {
      if (code !== null && code !== 0 && !disposed) {
        const logPath = logger.filePath;
        const logHint = logPath
          ? ` Error details have been written to ${logPath}`
          : '';

        logger.error(
          `RPC server crashed unexpectedly (exit code ${code}).${logHint}`
          + ' Please report this at https://github.com/huydo862003/typerighter/issues',
        );
      }
    });

    await new Promise<void>((resolve, reject) => {
      server?.once('error', reject);
      server?.listen(() => {
        server?.removeListener('error', reject);
        resolve();
      });
    });

    const host = server.host;
    const port = server.port;

    if (host === undefined || port === undefined) {
      throw new Error('RPC server started but host/port not available');
    }

    client = await RpcClient.connectTcp(host, port);

    vaultContext = new TypedownVaultContext(client);
    // Unref the child so it does not prevent Node from exiting after vite build finishes
    server.unref();

    process.on('exit', onExit);

    return vaultContext;
  }

  // 4. Tear down all resources
  function dispose () {
    if (disposed) return;
    disposed = true;

    process.removeListener('exit', onExit);
    process.removeListener('SIGINT', onSignal);
    process.removeListener('SIGTERM', onSignal);

    // Dispose the client (closes TCP socket), then let the server
    // detect the disconnect, save its incremental cache, and exit
    client?.dispose();
    server?.close();

    vaultContext = undefined;
    server = undefined;
    client = undefined;
  }

  return {
    root,
    logger,
    getVaultContext,
    dispose,
  };
}

// Walk up from `from` until a directory containing typedown.yaml or typedown.yml is found
export function resolveProjectRoot (from: string): string {
  let current = path.resolve(from);

  while (true) {
    if (hasConfigFile(current)) return current;

    const parent = path.dirname(current);

    if (parent === current) break;
    current = parent;
  }

  return path.resolve(from);
}

function hasConfigFile (directory: string): boolean {
  return CONFIG_FILE_NAMES.some((name) =>
    fs.existsSync(path.join(directory, name)));
}

function initializeLogFile (root: string): string | undefined {
  try {
    const localDirectory = path.join(root, '.typedown', '.local');
    const logDirectory = path.join(localDirectory, 'logs');

    fs.mkdirSync(logDirectory, {
      recursive: true,
    });

    const gitignorePath = path.join(localDirectory, '.gitignore');

    if (!fs.existsSync(gitignorePath)) {
      fs.writeFileSync(gitignorePath, '*\n');
    }

    const timestamp = new Date().toISOString()
      .replace(/[:.]/g, '-');

    return path.join(logDirectory, `${timestamp}.log`);
  } catch {
    return undefined;
  }
}
