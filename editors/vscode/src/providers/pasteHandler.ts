import {
  basename,
  dirname,
  join,
  relative,
} from 'node:path';
import type {
  CancellationToken,
  DataTransfer,
  DataTransferItem,
  DocumentPasteEditContext,
  DocumentPasteEditProvider,
  Range,
  TextDocument,
} from 'vscode';
import {
  DocumentDropOrPasteEditKind,
  DocumentPasteEdit,
  SnippetString,
  Uri,
  workspace,
} from 'vscode';
// Keep in sync with AssetKind::from_extension in typedown-lang
export const MIME_TO_EXTENSION: ReadonlyMap<string, string> = new Map([
  [
    'image/png',
    '.png',
  ],
  [
    'image/jpeg',
    '.jpg',
  ],
  [
    'image/svg+xml',
    '.svg',
  ],
  [
    'image/webp',
    '.webp',
  ],
  [
    'application/pdf',
    '.pdf',
  ],
]);

export class PasteEditProvider implements DocumentPasteEditProvider {
  async provideDocumentPasteEdits (
    document: TextDocument,
    _ranges: readonly Range[],
    dataTransfer: DataTransfer,
    _context: DocumentPasteEditContext,
    _token: CancellationToken,
  ): Promise<DocumentPasteEdit[] | undefined> {
    const match = findSupportedMime(dataTransfer);

    if (!match) {
      return undefined;
    }

    // findSupportedMime only returns mimeTypes present in MIME_TO_EXTENSION
    const extension = MIME_TO_EXTENSION.get(match.mimeType) ?? '';

    const binaryData = await match.item.asFile()?.data();

    if (!binaryData) {
      return undefined;
    }

    // Write the binary to _assets/ next to the document
    const documentDirectory = dirname(document.uri.fsPath);
    const assetsDirectory = join(documentDirectory, '_assets');

    const assetsUri = Uri.file(assetsDirectory);

    await workspace.fs.createDirectory(assetsUri);

    const stem = basename(document.uri.fsPath).replace(/\.[^.]+$/, '') || 'untitled';
    const filename = `${stem}-${Date.now()}${extension}`;
    const filePath = join(assetsDirectory, filename);
    const fileUri = Uri.file(filePath);

    await workspace.fs.writeFile(fileUri, binaryData);

    const relativePath = relative(documentDirectory, filePath);
    const snippet = new SnippetString();

    snippet.appendText(`\${fref("${relativePath}")}`);

    return [new DocumentPasteEdit(snippet, 'Paste as Typedown asset', DocumentDropOrPasteEditKind.Empty)];
  }
}

function findSupportedMime (dataTransfer: DataTransfer): {
  mimeType: string;
  item: DataTransferItem;
} | undefined {
  for (const mimeType of MIME_TO_EXTENSION.keys()) {
    const item = dataTransfer.get(mimeType);

    if (item) {
      return {
        mimeType,
        item,
      };
    }
  }

  return undefined;
}
