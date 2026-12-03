import {
  strictEqual,
} from 'node:assert';
// eslint-disable-next-line import/no-namespace
import * as vscode from 'vscode';
import {
  activate, openDocument, closeAllEditors, pauseMs,
} from '../helper';

suite('List Continuation', () => {
  suiteSetup(async () => {
    await activate();
  });

  teardown(async () => {
    await closeAllEditors();
  });

  test('Enter on ordered list increments the number', async () => {
    const document = await openDocument('list-continuation.td');

    await pauseMs(500);

    const editor = vscode.window.activeTextEditor!;

    // Place cursor at end of "1. First item" (line 2, after frontmatter)
    const line = 2;
    const lineText = document.lineAt(line).text;

    editor.selection = new vscode.Selection(
      new vscode.Position(line, lineText.length),
      new vscode.Position(line, lineText.length),
    );

    // Execute the enter command
    await vscode.commands.executeCommand('typedown.onEnterKey');
    await pauseMs(300);

    const newLine = document.lineAt(line + 1).text;

    strictEqual(
      newLine.trimEnd(),
      '2.',
      `expected "2." on the new line, got "${newLine}"`,
    );
  });

  test('Enter on empty ordered list removes the marker', async () => {
    const document = await openDocument('list-continuation.td');

    await pauseMs(500);

    const editor = vscode.window.activeTextEditor!;

    // Insert an empty ordered item at the end
    const lastLine = document.lineCount - 1;

    await editor.edit((editBuilder) => {
      editBuilder.insert(
        new vscode.Position(lastLine, document.lineAt(lastLine).text.length),
        '\n4. ',
      );
    });
    await pauseMs(100);

    const emptyItemLine = lastLine + 1;

    editor.selection = new vscode.Selection(
      new vscode.Position(emptyItemLine, 3),
      new vscode.Position(emptyItemLine, 3),
    );

    await vscode.commands.executeCommand('typedown.onEnterKey');
    await pauseMs(300);

    const lineAfter = document.lineAt(emptyItemLine).text;

    strictEqual(
      lineAfter,
      '',
      `expected empty line after removing marker, got "${lineAfter}"`,
    );
  });
});
