import {
  type ChildProcess, execFile, spawn,
} from 'node:child_process';
import {
  existsSync, readFileSync,
} from 'node:fs';
import path, {
  posix,
} from 'node:path';
import {
  createInterface,
} from 'node:readline';
import {
  parse as parseYaml,
} from 'yaml';
import type {
  Disposable, WebviewPanel, Uri,
} from 'vscode';
import {
  ViewColumn, commands, window, workspace,
} from 'vscode';
import {
  detectPackageManager,
  findProjectRoot,
} from '../utils';
import {
  getTdContentUrl,
} from './preview-utils';

const LOCAL_URL_RE = /https?:\/\/localhost:(\d+)/;

/**
 * Manages a singleton dev server and a webview panel that shows the live preview
 * The dev server starts on first preview open and stays alive for the session
 */
export class PreviewManager implements Disposable {
  private static instance: PreviewManager | undefined;
  private serverProcess: ChildProcess | undefined;
  private serverUrl: string | undefined;
  private basePath = '/';
  private panel: WebviewPanel | undefined;
  private startupTimeout: ReturnType<typeof setTimeout> | undefined;
  private disposables: Disposable[] = [];

  private constructor () {
    this.disposables.push(
      commands.registerCommand('typedown.openPreview', () => this.open()),
    );

    // Sync preview to active editor file
    this.disposables.push(
      window.onDidChangeActiveTextEditor((editor) => {
        if (
          editor
          && editor.document.languageId === 'typedown'
          && this.panel?.visible
        ) {
          this.navigateTo(editor.document.uri);
        }
      }),
    );
  }

  static getInstance (): PreviewManager {
    if (!PreviewManager.instance) {
      PreviewManager.instance = new PreviewManager();
    }

    return PreviewManager.instance;
  }

  dispose (): void {
    this.panel?.dispose();
    this.stopServer();

    for (const disposable of this.disposables) {
      disposable.dispose();
    }
  }

  async open (): Promise<void> {
    if (this.panel) {
      this.panel.reveal();

      return;
    }

    const url = this.serverUrl ?? await this.startServer();

    if (!url) return;

    this.serverUrl = url;
    this.showPanel(`${url}${this.basePath === '/' ? '/' : this.basePath + '/'}`);

    // Navigate to the currently active file
    if (window.activeTextEditor?.document.languageId === 'typedown') {
      this.navigateTo(window.activeTextEditor.document.uri);
    }
  }

  navigateTo (uri: Uri): void {
    const root = findProjectRoot(uri.fsPath, [
      'typedown.yaml',
      'typedown.yml',
    ])
      ?? workspace.workspaceFolders?.[0]?.uri.fsPath;

    if (!root) return;

    const relativePath = path.relative(root, uri.fsPath);
    const contentUrl = getTdContentUrl(relativePath);

    if (!contentUrl || !this.panel || !this.serverUrl) return;

    const fullUrl = `${this.serverUrl}${posix.join(this.basePath, contentUrl)}`;

    this.panel.webview.html = PreviewManager.buildHtml(fullUrl);
  }

  private showPanel (url: string): void {
    this.panel = window.createWebviewPanel(
      'typedownPreview',
      'Typedown Preview',
      ViewColumn.Beside,
      {
        enableScripts: true,
      },
    );

    this.panel.webview.html = PreviewManager.buildHtml(url);
    this.panel.onDidChangeViewState((event) => {
      void commands.executeCommand('setContext', 'typedownPreviewFocus', event.webviewPanel.active);
    });
    this.panel.onDidDispose(() => {
      this.panel = undefined;
      void commands.executeCommand('setContext', 'typedownPreviewFocus', false);
    });
  }

  // Forward a keyboard shortcut to the preview iframe
  sendShortcut (key: string, ctrlKey: boolean): void {
    this.panel?.webview.postMessage({
      type: 'shortcut',
      key,
      ctrlKey,
    });
  }

  private static buildHtml (url: string): string {
    const escapedUrl = url
      .replaceAll('&', '&amp;')
      .replaceAll('"', '&quot;');

    return `<!DOCTYPE html>
<html>
<head>
  <meta http-equiv="Content-Security-Policy" content="default-src 'none'; frame-src http://localhost:* http://127.0.0.1:*; style-src 'unsafe-inline'; script-src 'unsafe-inline';">
  <style>
    html, body { margin: 0; padding: 0; height: 100%; overflow: hidden; }
    iframe { width: 100%; height: 100%; border: none; }
  </style>
</head>
<body>
  <iframe id="preview" src="${escapedUrl}"></iframe>
  <script>
    window.addEventListener('message', function(event) {
      var data = event.data;
      if (data && data.type === 'shortcut') {
        var iframe = document.getElementById('preview');
        if (iframe && iframe.contentWindow) {
          iframe.contentWindow.dispatchEvent(new KeyboardEvent('keydown', {
            key: data.key,
            ctrlKey: data.ctrlKey,
            metaKey: data.ctrlKey,
            bubbles: true,
          }));
        }
      }
    });
  </script>
</body>
</html>`;
  }

  private async startServer (): Promise<string | undefined> {
    const activeFile = window.activeTextEditor?.document.uri.fsPath;
    const projectRoot = activeFile
      ? findProjectRoot(activeFile, [
        'typedown.yaml',
        'typedown.yml',
      ])
      : undefined;
    const cwd = projectRoot ?? workspace.workspaceFolders?.[0]?.uri.fsPath;

    if (!cwd) {
      void window.showErrorMessage('No typedown project found. Open a .td file inside a project first.');

      return undefined;
    }
    this.basePath = readBasePath(cwd);
    const resolved = await resolveTyperighter(cwd);

    this.serverProcess = spawn(resolved.command, resolved.args, {
      cwd,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      shell: resolved.shell,
      detached: process.platform !== 'win32',
    });

    return new Promise((resolve) => {
      this.startupTimeout = setTimeout(() => {
        this.startupTimeout = undefined;
        void window.showErrorMessage(
          'Dev server did not start within 30 seconds',
        );
        resolve(undefined);
      }, 30_000);

      if (this.serverProcess?.stdout) {
        const reader = createInterface({
          input: this.serverProcess.stdout,
        });

        reader.on('line', (line) => {
          const match = line.match(LOCAL_URL_RE);

          if (match) {
            this.clearStartupTimeout();
            resolve(`http://localhost:${match[1]}`);
          }
        });
      }

      if (this.serverProcess?.stderr) {
        const reader = createInterface({
          input: this.serverProcess.stderr,
        });

        reader.on('line', (line) => {
          console.error('[typedown-preview]', line);
        });
      }

      this.serverProcess?.on('error', (error) => {
        this.clearStartupTimeout();
        void window.showErrorMessage(
          `Failed to start dev server: ${error.message}`,
        );
        resolve(undefined);
      });

      this.serverProcess?.on('exit', (code) => {
        this.clearStartupTimeout();

        if (code !== null && code !== 0) {
          const message = code === 127
            ? `typerighter CLI not found. Run \`${detectPackageManager(cwd)} install\` in your project first.`
            : `Dev server exited with code ${code}`;

          void window.showErrorMessage(message);
        }

        this.serverProcess = undefined;
        this.serverUrl = undefined;
      });
    });
  }

  private clearStartupTimeout (): void {
    if (this.startupTimeout !== undefined) {
      clearTimeout(this.startupTimeout);
      this.startupTimeout = undefined;
    }
  }

  private stopServer (): void {
    this.clearStartupTimeout();

    if (this.serverProcess?.pid) {
      // On Unix, kill the process group to stop child processes too
      // On Windows, taskkill /T kills the process tree
      if (process.platform === 'win32') {
        spawn(
          'taskkill',
          [
            '/pid',
            String(this.serverProcess.pid),
            '/T',
            '/F',
          ],
          {
            shell: true,
          },
        );
      } else {
        try {
          process.kill(-this.serverProcess.pid, 'SIGTERM');
        } catch {
          this.serverProcess.kill();
        }
      }

      this.serverProcess = undefined;
      this.serverUrl = undefined;
    }
  }
}

// Read site.base_path from typedown.yaml, defaulting to "/"
function readBasePath (cwd: string): string {
  for (const name of [
    'typedown.yaml',
    'typedown.yml',
  ]) {
    const configPath = path.join(cwd, name);

    if (!existsSync(configPath)) continue;

    try {
      const content = readFileSync(configPath, 'utf-8');
      const config = parseYaml(content);

      if (typeof config?.site?.base_path === 'string') {
        return config.site.base_path;
      }
    } catch {
      // ignore parse errors
    }
  }

  return '/';
}

// Locate npx via which/where, falling back to bare npx
function resolveNpx (): Promise<string> {
  const command = process.platform === 'win32' ? 'where' : 'which';

  return new Promise((resolve) => {
    execFile(command, ['npx'], (error, stdout) => {
      if (error || !stdout.trim()) {
        resolve('npx');

        return;
      }

      resolve(stdout.trim().split('\n')[0]);
    });
  });
}

// Resolve the typerighter CLI: project-local binary first, then npx
async function resolveTyperighter (cwd: string): Promise<{
  command: string;
  args: string[];
  shell: boolean;
}> {
  // On Windows, npm shims are .cmd files
  const suffix = process.platform === 'win32' ? '.cmd' : '';
  const localBin = path.join(cwd, 'node_modules', '.bin', `typerighter${suffix}`);

  if (existsSync(localBin)) {
    return {
      command: localBin,
      args: [],
      shell: false,
    };
  }

  const npx = await resolveNpx();

  return {
    command: npx,
    args: ['typerighter'],
    shell: true,
  };
}
