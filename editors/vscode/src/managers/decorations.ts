import type {
  Disposable,
  TextEditor,
  TextEditorDecorationType,
} from 'vscode';
import {
  window,
  workspace,
  Range,
  Position,
} from 'vscode';

// Block patterns
const CODE_BLOCK_BEGIN = /^(\s*)(```+)/;
const CODE_BLOCK_END = /^(\s*)(```+)\s*$/;
const MATH_BLOCK_BEGIN = /^(\s*)(\$\$+)\s*$/;
const MATH_BLOCK_END = /^(\s*)(\$\$+)\s*$/;
const CONTAINER_BEGIN = /^(:::)\s+([\w-]+)/;
const CONTAINER_END = /^(:::)\s*$/;
const BLOCKQUOTE = /^(\s*>)/;
const HEADING = /^(#{1,6})\s/;

/**
 * Applies background color decorations to block-level elements
 */
export class DecorationManager implements Disposable {
  private static instance: DecorationManager | undefined;

  private disposables: Disposable[] = [];
  private updateTimer: ReturnType<typeof setTimeout> | undefined;

  private codeBlockDecoration: TextEditorDecorationType;
  private mathBlockDecoration: TextEditorDecorationType;
  private blockquoteDecoration: TextEditorDecorationType;
  private containerInfoDecoration: TextEditorDecorationType;
  private containerWarningDecoration: TextEditorDecorationType;
  private containerDangerDecoration: TextEditorDecorationType;
  private containerTipDecoration: TextEditorDecorationType;
  private containerDetailsDecoration: TextEditorDecorationType;
  private containerGenericDecoration: TextEditorDecorationType;
  private headingDecoration: TextEditorDecorationType;

  private constructor () {
    this.codeBlockDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(100, 100, 100, 0.08)',
      isWholeLine: true,
    });

    this.mathBlockDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(130, 90, 200, 0.06)',
      isWholeLine: true,
    });

    this.blockquoteDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(100, 100, 100, 0.05)',
      isWholeLine: true,
      borderWidth: '0 0 0 3px',
      borderStyle: 'solid',
      borderColor: 'rgba(100, 100, 100, 0.3)',
    });

    this.containerInfoDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(36, 87, 166, 0.08)',
      isWholeLine: true,
      borderWidth: '0 0 0 3px',
      borderStyle: 'solid',
      borderColor: 'rgba(36, 87, 166, 0.4)',
    });

    this.containerWarningDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(138, 90, 0, 0.08)',
      isWholeLine: true,
      borderWidth: '0 0 0 3px',
      borderStyle: 'solid',
      borderColor: 'rgba(138, 90, 0, 0.4)',
    });

    this.containerDangerDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(198, 40, 40, 0.08)',
      isWholeLine: true,
      borderWidth: '0 0 0 3px',
      borderStyle: 'solid',
      borderColor: 'rgba(198, 40, 40, 0.4)',
    });

    this.containerTipDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(46, 125, 50, 0.08)',
      isWholeLine: true,
      borderWidth: '0 0 0 3px',
      borderStyle: 'solid',
      borderColor: 'rgba(46, 125, 50, 0.4)',
    });

    this.containerDetailsDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(100, 100, 100, 0.06)',
      isWholeLine: true,
      borderWidth: '0 0 0 3px',
      borderStyle: 'solid',
      borderColor: 'rgba(100, 100, 100, 0.3)',
    });

    this.containerGenericDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(100, 100, 100, 0.04)',
      isWholeLine: true,
      borderWidth: '0 0 0 3px',
      borderStyle: 'solid',
      borderColor: 'rgba(100, 100, 100, 0.2)',
    });

    this.headingDecoration = window.createTextEditorDecorationType({
      backgroundColor: 'rgba(100, 100, 100, 0.04)',
      isWholeLine: true,
    });

    // Update on editor change
    this.disposables.push(
      window.onDidChangeActiveTextEditor((editor) => {
        if (editor) this.update(editor);
      }),
    );

    this.disposables.push(
      workspace.onDidChangeTextDocument((event) => {
        const editor = window.activeTextEditor;

        if (editor && event.document === editor.document) {
          this.scheduleUpdate(editor);
        }
      }),
    );

    // Initial update
    if (window.activeTextEditor) {
      this.update(window.activeTextEditor);
    }
  }

  static getInstance (): DecorationManager {
    if (!DecorationManager.instance) {
      DecorationManager.instance = new DecorationManager();
    }

    return DecorationManager.instance;
  }

  private scheduleUpdate (editor: TextEditor): void {
    if (this.updateTimer) clearTimeout(this.updateTimer);
    this.updateTimer = setTimeout(() => this.update(editor), 100);
  }

  dispose (): void {
    if (this.updateTimer) clearTimeout(this.updateTimer);
    this.codeBlockDecoration.dispose();
    this.mathBlockDecoration.dispose();
    this.blockquoteDecoration.dispose();
    this.containerInfoDecoration.dispose();
    this.containerWarningDecoration.dispose();
    this.containerDangerDecoration.dispose();
    this.containerTipDecoration.dispose();
    this.containerDetailsDecoration.dispose();
    this.containerGenericDecoration.dispose();
    this.headingDecoration.dispose();

    for (const disposable of this.disposables) {
      disposable.dispose();
    }

    DecorationManager.instance = undefined;
  }

  private update (editor: TextEditor): void {
    if (editor.document.languageId !== 'typedown') return;

    const blocks = this.findBlocks(editor);
    const codeRanges: Range[] = [];
    const mathRanges: Range[] = [];
    const blockquoteRanges: Range[] = [];
    const infoRanges: Range[] = [];
    const warningRanges: Range[] = [];
    const dangerRanges: Range[] = [];
    const tipRanges: Range[] = [];
    const detailsRanges: Range[] = [];
    const genericRanges: Range[] = [];
    const headingRanges: Range[] = [];

    for (const block of blocks) {
      const range = new Range(
        new Position(block.start, 0),
        new Position(block.end, editor.document.lineAt(block.end).text.length),
      );

      switch (block.kind) {
        case 'code': codeRanges.push(range); break;
        case 'math': mathRanges.push(range); break;
        case 'blockquote': blockquoteRanges.push(range); break;
        case 'container-info': infoRanges.push(range); break;
        case 'container-warning': warningRanges.push(range); break;
        case 'container-danger': dangerRanges.push(range); break;
        case 'container-tip': tipRanges.push(range); break;
        case 'container-details': detailsRanges.push(range); break;
        case 'container': genericRanges.push(range); break;
      }
    }

    // Find headings
    const lineCount = editor.document.lineCount;

    for (let index = 0; index < lineCount; index++) {
      const lineText = editor.document.lineAt(index).text;

      if (HEADING.test(lineText)) {
        headingRanges.push(new Range(new Position(index, 0), new Position(index, lineText.length)));
      }
    }

    editor.setDecorations(this.codeBlockDecoration, codeRanges);
    editor.setDecorations(this.mathBlockDecoration, mathRanges);
    editor.setDecorations(this.blockquoteDecoration, blockquoteRanges);
    editor.setDecorations(this.containerInfoDecoration, infoRanges);
    editor.setDecorations(this.containerWarningDecoration, warningRanges);
    editor.setDecorations(this.containerDangerDecoration, dangerRanges);
    editor.setDecorations(this.containerTipDecoration, tipRanges);
    editor.setDecorations(this.containerDetailsDecoration, detailsRanges);
    editor.setDecorations(this.containerGenericDecoration, genericRanges);
    editor.setDecorations(this.headingDecoration, headingRanges);
  }

  private findBlocks (editor: TextEditor): BlockRange[] {
    const blocks: BlockRange[] = [];
    const document = editor.document;
    const lineCount = document.lineCount;
    let index = 0;

    while (index < lineCount) {
      const lineText = document.lineAt(index).text;

      // Code block
      const codeMatch = lineText.match(CODE_BLOCK_BEGIN);

      if (codeMatch) {
        const start = index;

        index++;
        while (index < lineCount) {
          if (CODE_BLOCK_END.test(document.lineAt(index).text) && index !== start) break;
          index++;
        }

        blocks.push({
          start,
          end: index,
          kind: 'code',
        });
        index++;
        continue;
      }

      // Math block
      if (MATH_BLOCK_BEGIN.test(lineText)) {
        const start = index;

        index++;
        while (index < lineCount && !MATH_BLOCK_END.test(document.lineAt(index).text)) {
          index++;
        }

        blocks.push({
          start,
          end: index,
          kind: 'math',
        });
        index++;
        continue;
      }

      // Container block
      const containerMatch = lineText.match(CONTAINER_BEGIN);

      if (containerMatch) {
        const start = index;
        const containerType = containerMatch[2].toLowerCase();
        let depth = 1;

        index++;
        while (index < lineCount && 0 < depth) {
          const inner = document.lineAt(index).text;

          if (CONTAINER_BEGIN.test(inner)) depth++;
          if (CONTAINER_END.test(inner)) depth--;
          if (0 < depth) index++;
        }

        const kind = this.containerKind(containerType);

        blocks.push({
          start,
          end: index,
          kind,
        });
        index++;
        continue;
      }

      // Blockquote (consecutive lines)
      if (BLOCKQUOTE.test(lineText)) {
        const start = index;

        while (index < lineCount && BLOCKQUOTE.test(document.lineAt(index).text)) {
          index++;
        }

        blocks.push({
          start,
          end: index - 1,
          kind: 'blockquote',
        });
        continue;
      }

      index++;
    }

    return blocks;
  }

  private containerKind (containerType: string): BlockRange['kind'] {
    switch (containerType) {
      case 'info': case 'note': return 'container-info';
      case 'warning': case 'caution': return 'container-warning';
      case 'danger': case 'error': return 'container-danger';
      case 'tip': case 'success': return 'container-tip';
      case 'details': case 'spoiler': return 'container-details';
      default: return 'container';
    }
  }
}

interface BlockRange {
  start: number;
  end: number;
  kind: 'code' | 'math' | 'container-info' | 'container-warning' | 'container-danger' | 'container-tip' | 'container-details' | 'container' | 'blockquote';
}
