import type {
  ViteDevServer,
} from 'vite';
import {
  RESOLVED_VIRTUAL_APP_ID,
  PAGES_ID,
  SITE_DATA_ID,
  SEARCH_INDEX_ID,
  THEME_ID,
} from '@/node/lib/constants';
import type {
  PluginContext,
} from '@/node/lib/plugin-context';
import {
  generateAppEntry,
} from '@/node/lib/virtual-modules';
import {
  resolveUserComponents,
} from '@/node/lib/component/resolver';

export class VirtualApp {
  constructor (private readonly mountPath: string = '') {}

  async load (context: PluginContext): Promise<string> {
    const vaultContext = await context.getVaultContext();
    const config = await vaultContext.getConfig();
    const userComponents = await resolveUserComponents(
      config.components,
      context.root,
    );

    return generateAppEntry(
      {
        rootDir: config.rootDir,
        mountPath: this.mountPath,
        basePath: config.basePath,
        origin: config.origin ?? undefined,
        lang: config.lang,
        siteTitle: config.siteTitle,
        siteDescription: config.siteDescription,
        repo: config.repo ?? undefined,
        author: config.author ?? undefined,
        license: config.license ?? undefined,
        nav: config.nav,
        userComponents,
      },
      {
        theme: THEME_ID,
        pages: PAGES_ID,
        siteData: SITE_DATA_ID,
        searchIndex: SEARCH_INDEX_ID,
      },
    );
  }

  invalidate (server: ViteDevServer): void {
    const module_ = server.moduleGraph.getModuleById(RESOLVED_VIRTUAL_APP_ID);

    if (module_) server.moduleGraph.invalidateModule(module_);
  }
}
