import {
  ok, strictEqual,
} from 'node:assert';
// eslint-disable-next-line import/no-namespace
import * as vscode from 'vscode';
import {
  activate, openDocument, closeAllEditors, pauseMs,
} from '../helper';

describe('Syntax Highlighting', () => {
  before(async () => {
    await activate();
  });

  afterEach(async () => {
    await closeAllEditors();
  });

  it('should provide semantic tokens for typedown document', async () => {
    const document = await openDocument('alice.td');

    await pauseMs(1000);

    const tokens = await vscode.commands.executeCommand<vscode.SemanticTokens>(
      'vscode.provideDocumentSemanticTokens',
      document.uri,
    );

    ok(tokens, 'should provide semantic tokens');
    ok(5 <= tokens.data.length, `should have at least one semantic token (5 ints), got ${tokens.data.length} ints`);
  });

  it('should assign typedown language id to .td files', async () => {
    const document = await openDocument('alice.td');

    strictEqual(document.languageId, 'typedown', '.td files should have languageId "typedown"');
  });

  it('should not assign typedown language id to non-td files', async () => {
    const yamlDocument = await vscode.workspace.openTextDocument(
      vscode.Uri.joinPath(vscode.workspace.workspaceFolders![0].uri, 'typedown.yaml'),
    );

    ok(yamlDocument.languageId !== 'typedown', `typedown.yaml should not have languageId "typedown", got: ${yamlDocument.languageId}`);
  });
});
