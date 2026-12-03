import {
  ok, strictEqual,
} from 'node:assert';
// eslint-disable-next-line import/no-namespace
import * as vscode from 'vscode';
import {
  activate, openDocument, closeAllEditors, pauseMs,
} from '../helper';

suite('Auto Wrap', () => {
  suiteSetup(async () => {
    await activate();
  });

  teardown(async () => {
    await closeAllEditors();
    // Reset settings after each test
    const config = vscode.workspace.getConfiguration('typedown.autoWrap');

    await config.update('enabled', undefined, vscode.ConfigurationTarget.Global);
    await config.update('column', undefined, vscode.ConfigurationTarget.Global);
  });

  test('wraps a long paragraph line at the configured column', async () => {
    const config = vscode.workspace.getConfiguration('typedown.autoWrap');

    await config.update('enabled', true, vscode.ConfigurationTarget.Global);
    await config.update('column', 40, vscode.ConfigurationTarget.Global);

    const document = await openDocument('list-continuation.td');

    await pauseMs(500);

    const editor = vscode.window.activeTextEditor!;

    // Go to end of file and type a long paragraph
    const lastLine = document.lineCount - 1;

    await editor.edit((editBuilder) => {
      editBuilder.insert(
        new vscode.Position(lastLine, document.lineAt(lastLine).text.length),
        '\nThis is a very long line that should',
      );
    });
    await pauseMs(100);

    const insertedLine = lastLine + 1;
    const endPosition = new vscode.Position(insertedLine, document.lineAt(insertedLine).text.length);

    editor.selection = new vscode.Selection(endPosition, endPosition);

    // Type one more word to push past column 40
    await editor.edit((editBuilder) => {
      editBuilder.insert(endPosition, ' wrap');
    });
    await pauseMs(1000);

    // The line should have been split
    const lineCount = document.lineCount;

    ok(
      lastLine + 2 < lineCount,
      `expected line to be wrapped, line count: ${lineCount}`,
    );
  });

  test('does not wrap when disabled', async () => {
    const config = vscode.workspace.getConfiguration('typedown.autoWrap');

    await config.update('enabled', false, vscode.ConfigurationTarget.Global);
    await config.update('column', 40, vscode.ConfigurationTarget.Global);

    const document = await openDocument('list-continuation.td');

    await pauseMs(500);

    const editor = vscode.window.activeTextEditor!;
    const lastLine = document.lineCount - 1;
    const longLine = 'This is a very long line that should not be wrapped at all ever';

    await editor.edit((editBuilder) => {
      editBuilder.insert(
        new vscode.Position(lastLine, document.lineAt(lastLine).text.length),
        `\n${longLine}`,
      );
    });
    await pauseMs(300);

    const insertedLine = lastLine + 1;
    const lineText = document.lineAt(insertedLine).text;

    strictEqual(
      lineText,
      longLine,
      `line should not be wrapped when disabled, got "${lineText}"`,
    );
  });
});
