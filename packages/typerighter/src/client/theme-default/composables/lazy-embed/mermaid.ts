import {
  onMounted, onUnmounted,
} from 'vue';
import type {
  LazyEmbedContext,
} from './types';
import {
  mountDiagram,
} from './mountDiagram';

const CDN_URL = 'https://cdn.jsdelivr.net/npm/pele@1/+esm';

let peleModule: {
  render: (source: string) => {
    svg: string;
  };
} | undefined;
let idCounter = 0;

export function useMermaid (context: LazyEmbedContext): void {
  const options = {
    selector: '.td-mermaid-placeholder',
    onRender: renderPlaceholder,
    onVisible () {
      const link = document.createElement('link');

      link.rel = 'modulepreload';
      link.href = CDN_URL;
      document.head.appendChild(link);
    },
  };

  onMounted(() => context.register(options));
  onUnmounted(() => context.unregister(options));
}

async function loadPele () {
  if (peleModule) return peleModule;

  try {
    peleModule = await import(/* @vite-ignore */ CDN_URL) as typeof peleModule;
  } catch {
    return undefined;
  }

  return peleModule;
}

async function renderPlaceholder (element: Element) {
  const placeholder = element as HTMLPreElement;
  const code = placeholder.querySelector('code');

  if (!code) return;

  const source = code.textContent ?? '';
  const pele = await loadPele();

  if (!pele) return;

  const id = `td-mermaid-${idCounter++}`;
  const title = placeholder.getAttribute('data-title');

  try {
    const {
      svg,
    } = pele.render(source);

    mountDiagram(placeholder, {
      svg,
      source,
      title: title ?? undefined,
      label: 'Mermaid',
      diagramId: id,
    });
  } catch {
    placeholder.classList.add('td-mermaid-error');
  }
}
