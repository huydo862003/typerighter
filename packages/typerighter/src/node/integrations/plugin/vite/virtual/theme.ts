import type {
  ViteDevServer,
} from 'vite';
import {
  RESOLVED_THEME_ID,
} from '@/node/lib/constants';
import type {
  PluginContext,
} from '@/node/lib/plugin-context';
import {
  generateThemeModule,
} from '@/node/lib/virtual-modules';

export class VirtualTheme {
  async load (context: PluginContext): Promise<string> {
    const vaultContext = await context.getVaultContext();
    const config = await vaultContext.getConfig();

    return generateThemeModule(config.layout ?? undefined, context.root);
  }

  invalidate (server: ViteDevServer): void {
    const module_ = server.moduleGraph.getModuleById(RESOLVED_THEME_ID);

    if (module_) server.moduleGraph.invalidateModule(module_);
  }
}
