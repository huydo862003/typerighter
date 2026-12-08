import {
  ok,
} from 'node:assert';
// eslint-disable-next-line import/no-namespace
import * as vscode from 'vscode';
import {
  activate, openDocument, closeAllEditors, pauseMs,
} from '../helper';

describe('Formatting', () => {
  before(async () => {
    await activate();
  });

  afterEach(async () => {
    await closeAllEditors();
  });

  it('should return formatting edits array for typedown document', async () => {
    const document = await openDocument('alice.td');

    await pauseMs(1000);

    const edits = await vscode.commands.executeCommand<vscode.TextEdit[]>(
      'vscode.executeFormatDocumentProvider',
      document.uri,
      {
        tabSize: 2,
        insertSpaces: true,
      } as vscode.FormattingOptions,
    );

    ok(edits !== undefined && edits !== null, 'format provider should respond');
    ok(Array.isArray(edits), 'formatting result should be an array of TextEdits');
  });
});
