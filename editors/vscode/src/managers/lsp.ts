import {
  createConnection,
} from 'node:net';
import {
  spawn,
} from 'node:child_process';
import {
  createInterface,
} from 'node:readline';
import type {
  Disposable,
} from 'vscode';
import {
  window,
  workspace,
} from 'vscode';
import type {
  LanguageClientOptions,
  StreamInfo,
} from 'vscode-languageclient/node';
import {
  LanguageClient,
  RevealOutputChannelOn,
} from 'vscode-languageclient/node';
import {
  resolvePromptsAndExecute,
} from './command';
import {
  ensureBinary,
} from './ensureBinary';
import {
  LogManager,
} from './log';

export class LspManager implements Disposable {
  private static instance: LspManager | undefined;
  private client: LanguageClient | undefined;
  private serverProcess: ReturnType<typeof spawn> | undefined;
  private disposed = false;

  private constructor () {}

  // Resolves the binary and starts the LSP client
  // Never throws, errors are shown to the user via notification
  async start (): Promise<void> {
    if (this.client || this.disposed) return;

    let binaryPath: string;

    try {
      binaryPath = await ensureBinary();
    } catch (error) {
      window.showErrorMessage(`Typerighter: failed to set up LSP binary. ${error}`);

      return;
    }

    // Extension was deactivated while downloading
    if (this.disposed) return;

    // Configure the LSP client with document selectors and middleware
    const clientOptions: LanguageClientOptions = {
      documentSelector: [
        {
          scheme: 'file',
          language: 'typedown',
        },
        {
          scheme: 'file',
          language: 'typedown-yaml',
        },
      ],
      workspaceFolder: workspace.workspaceFolders?.[0],
      outputChannel: LogManager.getInstance().mainChannel,
      revealOutputChannelOn: RevealOutputChannelOn.Error,
      middleware: {
        executeCommand: async (command, args, next) => {
          if (command.startsWith('_typerighter.')) {
            if (this.client) {
              await resolvePromptsAndExecute(this.client, command, args);
            }

            return;
          }

          return next(command, args);
        },
      },
    };

    this.client = new LanguageClient(
      'typedown-lsp',
      'Typedown LSP',
      async (): Promise<StreamInfo> => {
        const handle = await startLspServer(binaryPath);

        this.serverProcess = handle.process;

        return handle.stream;
      },
      clientOptions,
    );

    await this.client.start();
  }

  static getInstance (): LspManager {
    if (!LspManager.instance) {
      LspManager.instance = new LspManager();
    }

    return LspManager.instance;
  }

  async dispose (): Promise<void> {
    this.disposed = true;

    // Stop LSP client first (sends shutdown request)
    await (this.client?.stop() ?? Promise.resolve());

    // Then signal the server to save cache and exit
    this.serverProcess?.kill('SIGTERM');
    this.serverProcess = undefined;
  }
}

interface ServerHandle {
  stream: StreamInfo;
  process: ReturnType<typeof spawn>;
}

// Spawn the LSP binary and read the TCP port it prints to stdout
function startLspServer (binaryPath: string): Promise<ServerHandle> {
  return new Promise((resolve, reject) => {
    const serverProcess = spawn(binaryPath, [], {
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    });

    const cleanup = () => serverProcess.kill();

    serverProcess.on('error', (error) => {
      cleanup();
      reject(error);
    });

    if (!serverProcess.stdout) {
      reject(new Error('LSP process stdout is not available'));

      return;
    }

    // Read one line from stdout - the binary prints its TCP address on startup
    const reader = createInterface({
      input: serverProcess.stdout,
    });

    reader.once('line', (line) => {
      reader.close();
      // Parse "host:port" printed by the binary
      const address = line.trim();
      const colonIndex = address.lastIndexOf(':');
      const host = address.slice(0, colonIndex);
      const port = Number(address.slice(colonIndex + 1));

      if (!port || !host) {
        cleanup();
        reject(new Error(`Invalid address from LSP binary: ${line}`));

        return;
      }

      const socket = createConnection({
        host,
        port,
      }, () => {
        resolve({
          stream: {
            reader: socket,
            writer: socket,
          },
          process: serverProcess,
        });
      });

      socket.on('error', (error) => {
        cleanup();
        reject(error);
      });
    });
  });
}
