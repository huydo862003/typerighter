import {
  type Disposable,
  type TextEditor,
  type TextEditorEdit,
  commands,
  Position,
  Range,
  SnippetString,
} from 'vscode';

// Patterns for list items with content
const ORDERED_RE = /^(\s*)(\d+)\.\s+(\S.*)/;
const BULLET_RE = /^(\s*)([-*+])\s+(\S.*)/;
const TASK_RE = /^(\s*)([-*+])\s+\[.\]\s+(\S.*)/;
const BLOCKQUOTE_TASK_RE = /^(\s*>)\s*([-*+])\s+\[.\]\s+(\S.*)/;
const BLOCKQUOTE_BULLET_RE = /^(\s*>)\s*([-*+])\s+(\S.*)/;
const BLOCKQUOTE_RE = /^(\s*>)\s+(\S.*)/;

// Patterns for empty list items (marker only, no content)
const ORDERED_EMPTY_RE = /^(\s*)\d+\.\s*$/;
const BULLET_EMPTY_RE = /^(\s*)[-*+]\s*$/;
const TASK_EMPTY_RE = /^(\s*)[-*+]\s+\[.\]\s*$/;
const BLOCKQUOTE_BULLET_EMPTY_RE = /^(\s*>)\s*[-*+]\s*$/;
const BLOCKQUOTE_TASK_EMPTY_RE = /^(\s*>)\s*[-*+]\s+\[.\]\s*$/;
const BLOCKQUOTE_EMPTY_RE = /^(\s*>)\s*$/;

/**
 * Handles Enter for all list types
 * Ordered lists get incremented numbers, bullet/task/blockquote lists get repeated markers
 * Empty items have their marker removed
 */
export class ListContinuationManager implements Disposable {
  private static instance: ListContinuationManager | undefined;

  private disposable: Disposable;

  private constructor () {
    this.disposable = commands.registerTextEditorCommand(
      'typedown.onEnterKey',
      (editor, edit) => this.handleEnter(editor, edit),
    );
  }

  static getInstance (): ListContinuationManager {
    if (!ListContinuationManager.instance) {
      ListContinuationManager.instance = new ListContinuationManager();
    }

    return ListContinuationManager.instance;
  }

  dispose (): void {
    this.disposable.dispose();
    ListContinuationManager.instance = undefined;
  }

  private handleEnter (editor: TextEditor, _edit: TextEditorEdit): void {
    const document = editor.document;
    const selection = editor.selection;
    const line = document.lineAt(selection.active.line);
    const lineText = line.text;

    // Empty items: remove the marker
    const emptyResult = this.tryRemoveEmpty(editor, line.lineNumber, lineText);

    if (emptyResult) return;

    // Items with content: continue the list
    const continueResult = this.tryContinue(editor, selection.active, lineText);

    if (continueResult) return;

    // Not a list line: insert plain newline
    void editor.insertSnippet(new SnippetString('\n'));
  }

  private tryRemoveEmpty (
    editor: TextEditor,
    lineNumber: number,
    lineText: string,
  ): boolean {
    const patterns = [
      TASK_EMPTY_RE,
      BULLET_EMPTY_RE,
      ORDERED_EMPTY_RE,
      BLOCKQUOTE_TASK_EMPTY_RE,
      BLOCKQUOTE_BULLET_EMPTY_RE,
      BLOCKQUOTE_EMPTY_RE,
    ];

    for (const pattern of patterns) {
      const match = lineText.match(pattern);

      if (match) {
        const indent = match[1];

        void editor.edit((editBuilder) => {
          editBuilder.delete(
            new Range(
              new Position(lineNumber, indent.length),
              new Position(lineNumber, lineText.length),
            ),
          );
        });

        return true;
      }
    }

    return false;
  }

  private tryContinue (
    editor: TextEditor,
    position: Position,
    lineText: string,
  ): boolean {
    let nextMarker: string | undefined;

    // Blockquote task list
    let match = lineText.match(BLOCKQUOTE_TASK_RE);

    if (match) {
      nextMarker = `${match[1]} ${match[2]} [ ] `;
    }

    // Blockquote bullet list
    if (!nextMarker) {
      match = lineText.match(BLOCKQUOTE_BULLET_RE);
      if (match) nextMarker = `${match[1]} ${match[2]} `;
    }

    // Blockquote text
    if (!nextMarker) {
      match = lineText.match(BLOCKQUOTE_RE);
      if (match) nextMarker = `${match[1]} `;
    }

    // Task list
    if (!nextMarker) {
      match = lineText.match(TASK_RE);
      if (match) nextMarker = `${match[1]}${match[2]} [ ] `;
    }

    // Ordered list (increment number)
    if (!nextMarker) {
      match = lineText.match(ORDERED_RE);

      if (match) {
        const indent = match[1];
        const currentNumber = parseInt(match[2], 10);

        nextMarker = `${indent}${currentNumber + 1}. `;
      }
    }

    // Bullet list
    if (!nextMarker) {
      match = lineText.match(BULLET_RE);
      if (match) nextMarker = `${match[1]}${match[2]} `;
    }

    if (nextMarker) {
      void editor.insertSnippet(
        new SnippetString(`\n${nextMarker}`),
        position,
      );

      return true;
    }

    return false;
  }
}
