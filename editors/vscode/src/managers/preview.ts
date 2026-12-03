import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import {
  createInterface,
} from 'node:readline';
import type {
  Disposable,
  WebviewPanel,

  Uri,
} from 'vscode';
import {
  ViewColumn,
  commands,
  window,
  workspace,
} from 'vscode';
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
  private panel: WebviewPanel | undefined;
  private disposables: Disposable[] = [];

  private constructor () {
    this.disposables.push(
      commands.registerCommand('typedown.openPreview', () => this.open()),
    );

    // Sync preview to active editor file
    this.disposables.push(
      window.onDidChangeActiveTextEditor((editor) => {
        if (editor && editor.document.languageId === 'typedown' && this.panel?.visible) {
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

    PreviewManager.instance = undefined;
  }

  private async open (): Promise<void> {
    // Reuse existing panel if open
    if (this.panel) {
      this.panel.reveal(ViewColumn.Beside);

      if (window.activeTextEditor) {
        this.navigateTo(window.activeTextEditor.document.uri);
      }

      return;
    }

    // Start dev server if not running
    if (!this.serverUrl) {
      const url = await this.startServer();

      if (!url) return;

      this.serverUrl = url;
    }

    this.panel = window.createWebviewPanel(
      'typedown.preview',
      'Typedown Preview',
      ViewColumn.Beside,
      {
        enableScripts: true,
        retainContextWhenHidden: true,
      },
    );

    this.panel.onDidDispose(() => {
      this.panel = undefined;
    });

    if (window.activeTextEditor) {
      this.navigateTo(window.activeTextEditor.document.uri);
    }
  }

  private navigateTo (fileUri: Uri): void {
    if (!this.panel || !this.serverUrl) return;

    const workspaceFolder = workspace.workspaceFolders?.[0];

    if (!workspaceFolder) return;

    const relativePath = workspace.asRelativePath(fileUri, false);
    const pageUrl = getTdContentUrl(relativePath);
    const fullUrl = `${this.serverUrl}${pageUrl}`;

    this.panel.webview.html = this.buildHtml(fullUrl);
  }

  private buildHtml (url: string): string {
    const escapedUrl = url.replace(/"/g, '&quot;');

    return `<!DOCTYPE html>
<html>
<head>
  <meta http-equiv="Content-Security-Policy" content="default-src 'none'; frame-src http://localhost:* http://127.0.0.1:*; style-src 'unsafe-inline';">
  <style>
    html, body { margin: 0; padding: 0; height: 100%; overflow: hidden; }
    iframe { width: 100%; height: 100%; border: none; }
  </style>
</head>
<body>
  <iframe src="${escapedUrl}"></iframe>
</body>
</html>`;
  }

  private startServer (): Promise<string | undefined> {
    return new Promise((resolve) => {
      const workspaceFolder = workspace.workspaceFolders?.[0];

      if (!workspaceFolder) {
        void window.showErrorMessage('No workspace folder open');
        resolve(undefined);

        return;
      }

      const cwd = workspaceFolder.uri.fsPath;

      const isWindows = process.platform === 'win32';

      this.serverProcess = spawn('npx', ['typerighter'], {
        cwd,
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
        shell: isWindows,
        detached: !isWindows,
      });

      const timeout = setTimeout(() => {
        void window.showErrorMessage('Dev server did not start within 30 seconds');
        resolve(undefined);
      }, 30000);

      if (this.serverProcess.stdout) {
        const reader = createInterface({
          input: this.serverProcess.stdout,
        });

        reader.on('line', (line) => {
          const match = line.match(LOCAL_URL_RE);

          if (match) {
            clearTimeout(timeout);
            resolve(`http://localhost:${match[1]}`);
          }
        });
      }

      if (this.serverProcess.stderr) {
        const reader = createInterface({
          input: this.serverProcess.stderr,
        });

        reader.on('line', (line) => {
          // Forward dev server errors to the output channel
          console.error('[typedown-preview]', line);
        });
      }

      this.serverProcess.on('error', (error) => {
        clearTimeout(timeout);
        void window.showErrorMessage(`Failed to start dev server: ${error.message}`);
        resolve(undefined);
      });

      this.serverProcess.on('exit', (code) => {
        clearTimeout(timeout);

        if (code !== null && code !== 0) {
          void window.showErrorMessage(`Dev server exited with code ${code}`);
        }

        this.serverProcess = undefined;
        this.serverUrl = undefined;
      });
    });
  }

  private stopServer (): void {
    if (this.serverProcess?.pid) {
      // On Unix, kill the process group to stop child processes too
      // On Windows, taskkill /T kills the process tree
      if (process.platform === 'win32') {
        spawn('taskkill', [
          '/pid',
          String(this.serverProcess.pid),
          '/T',
          '/F',
        ], {
          shell: true,
        });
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
