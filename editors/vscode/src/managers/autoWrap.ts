import {
  type Disposable, type TextDocumentChangeEvent,
  workspace, Position, Range, WorkspaceEdit,
} from 'vscode';

// Lines that should NOT be wrapped (block-level syntax)
const SKIP_LINE_RE = /^\s*(?:[-*+]\s|>\s|\d+\.\s|#{1,6}\s|```|:::|---|\||\$\$|!\[)/;

/**
 * Inserts a line break when typing past the configured column
 * in paragraph text, at the last word boundary before the column
 */
export class AutoWrapManager implements Disposable {
  private static instance: AutoWrapManager | undefined;

  private disposable: Disposable;

  private constructor () {
    this.disposable = workspace.onDidChangeTextDocument(
      (event) => this.handleChange(event),
    );
  }

  static getInstance (): AutoWrapManager {
    if (!AutoWrapManager.instance) {
      AutoWrapManager.instance = new AutoWrapManager();
    }

    return AutoWrapManager.instance;
  }

  dispose (): void {
    this.disposable.dispose();
    AutoWrapManager.instance = undefined;
  }

  private handleChange (event: TextDocumentChangeEvent): void {
    if (event.document.languageId !== 'typedown') return;

    const config = workspace.getConfiguration('typedown.autoWrap');

    if (!config.get<boolean>('enabled', true)) return;

    const column = config.get<number>('column', 80);

    // Only process the last change to avoid stale line references with multi-cursor
    const change = event.contentChanges[event.contentChanges.length - 1];

    if (!change) return;

    // Skip newlines to prevent recursion, skip multi-line inserts (paste)
    if (change.text.includes('\n')) return;
    if (change.text.length === 0) return;

    const line = event.document.lineAt(change.range.start.line);
    const lineText = line.text;

    // Skip block-level syntax lines
    if (SKIP_LINE_RE.test(lineText)) return;

    // Only wrap if the line exceeds the column
    if (lineText.length <= column) return;

    // Find the last space before or at the column
    const breakAt = lineText.lastIndexOf(' ', column);

    if (breakAt <= 0) return;

    const edit = new WorkspaceEdit();

    edit.replace(
      event.document.uri,
      new Range(new Position(line.lineNumber, breakAt), new Position(line.lineNumber, breakAt + 1)),
      '\n',
    );
    void workspace.applyEdit(edit);
  }
}
