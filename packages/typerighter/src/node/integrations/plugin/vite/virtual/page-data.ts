import type {
  ViteDevServer,
} from 'vite';
import {
  PAGE_DATA_PREFIX,
  RESOLVED_PAGE_DATA_PREFIX,
  PAGE_DATA_EVENT,
} from '@/node/lib/constants';
import type {
  TypedownVaultContext,
} from '@/node/lib/vault-context';
import {
  buildPageData,
} from '@/node/lib/markdown-render/vue';

export class VirtualPageData {
  private moduleCache = new Map<string, string>();

  resolve (id: string): string | undefined {
    if (id.startsWith(PAGE_DATA_PREFIX)) {
      return '\0' + id;
    }
  }

  isResolved (resolvedId: string): boolean {
    return resolvedId.startsWith(RESOLVED_PAGE_DATA_PREFIX);
  }

  // Precompute all page data modules so load() can return synchronously
  async fetchSync (context: TypedownVaultContext): Promise<void> {
    const allPaths = await context.listFiles();
    const resources = await context.getFiles(allPaths);

    for (let index = 0; index < allPaths.length; index++) {
      const filepath = allPaths[index];
      const pageData = await buildPageData(context, resources[index], filepath);

      this.moduleCache.set(filepath, buildModule(filepath, pageData));
    }
  }

  load (resolvedId: string): string | undefined {
    const filepath = decodeURIComponent(
      resolvedId.slice(RESOLVED_PAGE_DATA_PREFIX.length),
    );
    const hit = this.moduleCache.get(filepath);

    return hit;
  }

  // Fallback for dev mode where fetchSync hasn't been called
  async fetchAsync (resolvedId: string, context: TypedownVaultContext): Promise<string> {
    const filepath = decodeURIComponent(
      resolvedId.slice(RESOLVED_PAGE_DATA_PREFIX.length),
    );
    const cached = this.moduleCache.get(filepath);

    if (cached) return cached;

    const resource = await context.getFile(filepath);
    const pageData = await buildPageData(context, resource, filepath);
    const module = buildModule(filepath, pageData);

    this.moduleCache.set(filepath, module);

    return module;
  }

  // Send fresh page data via HMR so route.data updates without Vue SFC setup re-running
  notifyHmrClient (
    server: ViteDevServer,
    context: TypedownVaultContext,
    filepath: string,
  ): void {
    context
      .getFile(filepath)
      .then(async (resource) => {
        const pageData = await buildPageData(context, resource, filepath);

        this.moduleCache.set(filepath, buildModule(filepath, pageData));

        server.hot.send({
          type: 'custom',
          event: PAGE_DATA_EVENT,
          data: {
            filepath,
            pageData,
          },
        });
      })
      .catch((error) => {
        console.error(
          '[typedown] Failed to send page data:',
          error instanceof Error ? error.message : error,
        );
      });
  }
}

function buildModule (filepath: string, pageData: unknown): string {
  return `
import { shallowRef } from 'vue'
export const pageData = shallowRef(${JSON.stringify(pageData)})
if (import.meta.hot) {
  import.meta.hot.on(${JSON.stringify(PAGE_DATA_EVENT)}, (event) => {
    if (event.filepath === ${JSON.stringify(filepath)}) pageData.value = event.pageData
  })
  import.meta.hot.accept()
}`;
}
