import {
  resolve,
} from 'node:path';
import pc from 'picocolors';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import {
  normalizePath, type Plugin, type ViteDevServer,
} from 'vite';
import {
  VirtualApp,
} from './virtual/app';
import {
  VirtualPages,
} from './virtual/pages';
import {
  VirtualPageData,
} from './virtual/page-data';
import {
  VirtualTheme,
} from './virtual/theme';
import {
  VirtualSiteData,
} from './virtual/site-data';
import {
  VirtualSearchIndex,
} from './virtual/search-index';
import {
  VirtualTdLinkGraph,
} from './virtual/link-graph';
import {
  VirtualResources,
} from './virtual/resources';
import {
  resolveAliases,
} from './alias';
import {
  vaultAssets, virtualHtml,
} from './middleware';
import {
  componentContractPlugin,
} from './subplugins/component-contract';
import {
  VIRTUAL_APP_ID,
  RESOLVED_VIRTUAL_APP_ID,
  PAGES_ID,
  RESOLVED_PAGES_ID,
  SITE_DATA_ID,
  RESOLVED_SITE_DATA_ID,
  SEARCH_INDEX_ID,
  RESOLVED_SEARCH_INDEX_ID,
  COMPONENT_RESOURCES_PREFIX,
  RESOLVED_COMPONENT_RESOURCES_PREFIX,
  THEME_ID,
  RESOLVED_THEME_ID,
  LINK_GRAPH_ID,
  RESOLVED_LINK_GRAPH_ID,
} from '@/node/lib/constants';
import {
  isRpcCancelled,
} from '@/node/lib/vault-context';
import {
  createPluginContext,
  resolveProjectRoot,
  type PluginContext,
} from '@/node/lib/plugin-context';
import {
  renderToVueSfc,
} from '@/node/lib/markdown-render';
import {
  buildSite,
} from '@/node/ssg';
import {
  contentPath,
} from '@/shared';

export {
  THEME_ID,
  PAGES_ID,
  SITE_DATA_ID,
  SEARCH_INDEX_ID,
  PAGE_DATA_EVENT,
} from '@/node/lib/constants';

export interface TypedownPluginCache {
  devHtml: string | undefined;
  basePath: string;
  rootDirectory: string;
}

export interface TypedownPluginOptions {
  // @internal Used by buildSite to share the RPC connection
  context?: PluginContext;
  /** Vault directory relative to the host project root */
  root?: string;
}

export function typedown (options: TypedownPluginOptions = {}): Plugin[] {
  let context = options.context;
  let server: ViteDevServer | undefined;
  let hostOutDirectory: string;
  let hostBase: string;

  const virtualApp = new VirtualApp(options.root ?? '');
  const virtualTheme = new VirtualTheme();
  const virtualPages = new VirtualPages(options.root ?? '');
  const virtualPageData = new VirtualPageData();
  const virtualSiteData = new VirtualSiteData();
  const virtualSearchIndex = new VirtualSearchIndex();
  const virtualResources = new VirtualResources();
  const virtualLinkGraph = new VirtualTdLinkGraph();

  const cache: TypedownPluginCache = {
    devHtml: undefined,
    basePath: '/',
    rootDirectory: 'vault',
  };

  function resolveTdContext () {
    if (context === undefined)
      throw new Error('typedown plugin not initialized');

    return context.getVaultContext();
  }

  async function loadVirtualModule (id: string): Promise<string | undefined> {
    if (virtualPageData.isResolved(id)) {
      return (
        virtualPageData.load(id)
        ?? (await virtualPageData.fetchAsync(id, await resolveTdContext()))
      );
    }

    if (id.startsWith(RESOLVED_COMPONENT_RESOURCES_PREFIX)) {
      const componentType = id.slice(RESOLVED_COMPONENT_RESOURCES_PREFIX.length);

      await virtualResources.fetch(await resolveTdContext(), componentType);

      return virtualResources.load(componentType);
    }

    const vaultContext = await resolveTdContext();

    switch (id) {
      case RESOLVED_SEARCH_INDEX_ID: return virtualSearchIndex.load();
      case RESOLVED_LINK_GRAPH_ID: return virtualLinkGraph.load();
      case RESOLVED_SITE_DATA_ID: return virtualSiteData.load();
      case RESOLVED_PAGES_ID: return virtualPages.load(vaultContext);
      case RESOLVED_VIRTUAL_APP_ID: return virtualApp.load(context!);
      case RESOLVED_THEME_ID: return virtualTheme.load(context!);
      default: return undefined;
    }
  }

  const typedownPlugin: Plugin = {
    name: 'vite-plugin-typedown',

    enforce: 'pre',

    async config (userConfig) {
      if (!context) {
        const root = options.root
          ? resolve(userConfig.root ?? process.cwd(), options.root)
          : resolveProjectRoot(userConfig.root ?? process.cwd());

        context = createPluginContext(root);
      }

      hostBase = userConfig.base ?? '/';

      const vaultContext = await resolveTdContext();
      const tdConfig = await vaultContext.getConfig();

      return {
        base: userConfig.base ?? tdConfig.basePath,
        publicDir: tdConfig.publicDir,
        server: {
          port: userConfig.server?.port ?? 8686,
          strictPort: userConfig.server?.strictPort ?? false,
        },
        resolve: {
          alias: resolveAliases(),
        },
        ssr: {
          // Bundle typerighter into SSR entry to avoid dual Vue instances (as vite in ssr doesnt bundle node_modules)
          noExternal: ['typerighter'],
        },
      };
    },

    configResolved (config) {
      hostOutDirectory = resolve(config.root, config.build.outDir);
    },

    async buildStart () {
      // In production builds, run vault check upfront and fail on errors
      if (server) return;

      const vaultContext = await resolveTdContext();
      const config = await vaultContext.getConfig();
      const rootDirectory = resolve(config.rootDir);

      // Eagerly populate site data, search index, and link graph for the client bundle
      virtualSearchIndex.index(rootDirectory);
      await virtualSiteData.fetchSync(vaultContext);
      await virtualLinkGraph.fetchSync(vaultContext);

      await virtualPageData.fetchSync(vaultContext);

      const report = await vaultContext.checkVault({
        includeLint: false,
      });

      printDiagnostics(report.diagnostics);

      if (0 < report.errorCount) {
        const lines = report.diagnostics
          .filter((diagnostic) => diagnostic.severity === 'error')
          .map(
            (diagnostic) =>
              `  ${diagnostic.filepath}:${diagnostic.line}:${diagnostic.column} - ${diagnostic.message} (${diagnostic.code})`,
          );

        this.error(
          `Vault check failed with ${report.errorCount} error(s):
${lines.join('\n')}`,
        );
      }
    },

    // Resolve virtual module IDs
    resolveId (id) {
      if (id === '/' + VIRTUAL_APP_ID || id === VIRTUAL_APP_ID)
        return RESOLVED_VIRTUAL_APP_ID;
      if (id === PAGES_ID) return RESOLVED_PAGES_ID;
      if (id.startsWith(COMPONENT_RESOURCES_PREFIX)) return '\0' + id;
      const resolvedPageData = virtualPageData.resolve(id);

      if (resolvedPageData) return resolvedPageData;
      if (id === SITE_DATA_ID) return RESOLVED_SITE_DATA_ID;
      if (id === SEARCH_INDEX_ID) return RESOLVED_SEARCH_INDEX_ID;
      if (id === LINK_GRAPH_ID) return RESOLVED_LINK_GRAPH_ID;
      if (id === THEME_ID) return RESOLVED_THEME_ID;
    },

    // Serve virtual modules - filter skips non-virtual IDs in Rolldown
    load: {
      filter: {
        id: /^\0/,
      },
      async handler (id) {
        try {
          return await loadVirtualModule(id);
        } catch (error) {
          if (!isRpcCancelled(error)) {
            this.error(error instanceof Error ? error : String(error));
          }
          throw error;
        }
      },
    },

    async configureServer (devServer) {
      server = devServer;
      const vaultContext = await resolveTdContext();
      const config = await vaultContext.getConfig();
      const rootDirectory = resolve(config.rootDir);

      // Seed sidebar from disk (instant), then upgrade via RPC in background
      virtualSearchIndex.index(rootDirectory);
      virtualSiteData.scan(rootDirectory);
      virtualSiteData.fetch(vaultContext, server);
      virtualLinkGraph.fetch(vaultContext, server);

      // Print vault diagnostics after the server URL is shown
      devServer.httpServer?.once('listening', async () => {
        const report = await vaultContext.checkVault();

        if (0 < report.diagnostics.length) {
          console.error('');
          printDiagnostics(report.diagnostics);
        }
      });

      // Config changes require full reload
      vaultContext.rpc.onConfigChanged(() => {
        if (!server) return;
        cache.devHtml = undefined;
        virtualSiteData.clear();
        virtualApp.invalidate(server);
        virtualTheme.invalidate(server);
        virtualPages.invalidate(server);
        hmrFullReload(server);
        virtualSiteData.fetch(vaultContext, server);
      });

      // Component contract changes require re-registering user components
      vaultContext.rpc.onComponentContractChanged(() => {
        if (!server) return;
        virtualApp.invalidate(server);
        hmrFullReload(server);
      });

      // Invalidate a file's .td modules and send HMR update to the browser
      // Page data modules are NOT invalidated here - they self-accept and receive updates via WS events
      function notifyFileModulesHmrClient (...filepaths: string[]) {
        if (!server) return;
        vaultContext
          .getConfig()
          .then((config) => {
            if (!server) return;
            const updates: ReturnType<typeof makeHmrUpdate>[] = [];

            for (const filepath of filepaths) {
              const absolute = normalizePath(
                resolve(server.config.root, config.rootDir, filepath),
              );
              const modules = server.moduleGraph.getModulesByFile(absolute);

              if (!modules?.size) continue;

              for (const module_ of modules) {
                server.moduleGraph.invalidateModule(module_);
                updates.push(makeHmrUpdate(module_));
              }
            }

            if (0 < updates.length) {
              server.hot.send({
                type: 'update',
                updates,
              });
            }
          })
          .catch(() => { });
      }

      // Body-only change: the hot path (~90% of edits)
      // No sidebar fetch, no search reindex - just re-render the page
      vaultContext.rpc.onContentBodyChanged(
        ({
          filepath, affectedFiles = [], componentResources = [],
        }) => {
          if (!server) return;
          notifyFileModulesHmrClient(filepath, ...affectedFiles);
          virtualPageData.notifyHmrClient(server, vaultContext, filepath);
          for (const type of virtualResources.patchFile(
            filepath,
            componentResources,
          )) {
            virtualResources.notifyHmrClient(server, type);
          }
        },
      );

      // Frontmatter changed: patch sidebar locally, reindex search
      vaultContext.rpc.onContentMetadataChanged(
        ({
          filepath,
          affectedFiles = [],
          sidebar,
          componentResources = [],
        }) => {
          if (!server) return;

          if (sidebar) {
            virtualSiteData.upsertSidebarEntry(sidebar);
          }

          virtualSiteData.notifyHmrClient(server);
          virtualSearchIndex.reindex(rootDirectory, filepath);
          virtualSearchIndex.notifyHmrClient(server);
          notifyFileModulesHmrClient(filepath, ...affectedFiles);
          virtualPageData.notifyHmrClient(server, vaultContext, filepath);
          for (const type of virtualResources.patchFile(
            filepath,
            componentResources,
          )) {
            virtualResources.notifyHmrClient(server, type);
          }
          virtualLinkGraph.fetch(vaultContext, server);
        },
      );

      // New file created: add to sidebar
      vaultContext.rpc.onContentCreated(
        ({
          filepath, sidebar, componentResources = [],
        }) => {
          if (!server) return;

          if (sidebar) {
            virtualSiteData.upsertSidebarEntry(sidebar);
          }

          virtualSiteData.notifyHmrClient(server);
          virtualSearchIndex.reindex(rootDirectory, filepath);
          virtualSearchIndex.notifyHmrClient(server);
          virtualPages.invalidate(server);
          for (const type of virtualResources.patchFile(
            filepath,
            componentResources,
          )) {
            virtualResources.notifyHmrClient(server, type);
          }
          virtualLinkGraph.fetch(vaultContext, server);
        },
      );

      // File deleted: remove from sidebar
      vaultContext.rpc.onContentDeleted(({
        filepath,
      }) => {
        if (!server) return;

        virtualSiteData.removeSidebarEntry(filepath);
        virtualSiteData.notifyHmrClient(server);
        virtualSearchIndex.reindex(rootDirectory, filepath);
        virtualSearchIndex.notifyHmrClient(server);
        virtualPages.invalidate(server);
        notifyFileModulesHmrClient(filepath);
        virtualResources.removeFile(filepath, server);
        virtualLinkGraph.fetch(vaultContext, server);
      });

      // Schema changed: patch schema locally
      vaultContext.rpc.onSchemaChanged(({
        schema, properties,
      }) => {
        if (!server) return;

        virtualSiteData.patchSchema(schema, properties);
        virtualSiteData.notifyHmrClient(server);
        hmrInvalidateAll(server);
      });

      // Schema deleted
      vaultContext.rpc.onSchemaDeleted(({
        schema,
      }) => {
        if (!server) return;

        virtualSiteData.removeSchema(schema);
        virtualSiteData.notifyHmrClient(server);
        hmrInvalidateAll(server);
      });

      const initialConfig = await vaultContext.getConfig();

      cache.basePath = initialConfig.basePath;
      cache.rootDirectory = initialConfig.rootDir;

      vaultContext.rpc.onConfigChanged(
        (updated: {
          basePath: string;
          rootDir: string;
        }) => {
          cache.basePath = updated.basePath;
          cache.rootDirectory = updated.rootDir;
          cache.devHtml = undefined;
        },
      );

      devServer.middlewares.use(vaultAssets(devServer, cache));
      devServer.middlewares.use(virtualHtml(devServer, vaultContext, cache));
    },

    async transform (_, id) {
      const cleanId = id.split('?')[0];

      if (!contentPath.isContentFile(cleanId)) return;

      if (contentPath.isTypeFile(cleanId)) {
        return {
          code: `<script>import theme from '${THEME_ID}'; import { TdNotFound } from 'typerighter/client/theme-default'; export default theme.NotFound || TdNotFound; export const pageData = { frontmatter: {}, headings: [], title: '' };</script>`,
          map: null,
        };
      }

      const vaultContext = await resolveTdContext();
      const config = await vaultContext.getConfig();
      const relativePath = contentPath.stripPrefix(cleanId, config.rootDir);

      try {
        const resource = await vaultContext.getFile(relativePath);
        const {
          vueSrc,
        } = await renderToVueSfc(
          vaultContext,
          resource,
          relativePath,
        );

        return {
          code: vueSrc,
          map: null,
        };
      } catch (error) {
        // Cancellation during rapid edits is expected, skip the transform
        if (isRpcCancelled(error)) return;

        const message = error instanceof Error ? error.message : String(error);

        this.error(
          `[typedown] Failed to transform ${relativePath}: ${message}`,
        );
      }
    },

    handleHotUpdate ({
      file,
    }) {
      if (contentPath.isContentFile(file)) return [];
    },

    async closeBundle () {
      // When context was provided externally (CLI), the caller manages the build
      if (options.context) return;
      if (!context) return;

      try {
        const vaultContext = await context.getVaultContext();
        const config = await vaultContext.getConfig();
        const basePath = config.basePath;
        const subpath = basePath.startsWith(hostBase)
          ? basePath.slice(hostBase.length)
          : basePath.replace(/^\//, '');

        await buildSite(context, {
          outDir: resolve(hostOutDirectory, subpath),
          base: basePath,
        });
      } finally {
        context.dispose();
      }
    },
  };

  const vuePlugin = vue({
    include: options.root
      ? new RegExp(
        `${options.root.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}/.*\\.(?:vue|td)$`,
      )
      : /\.(?:vue|td)$/,
    template: {
      transformAssetUrls: false,
    },
  });

  return [
    typedownPlugin,
    componentContractPlugin(() => context),
    vuePlugin,
    ...tailwindcss(),
  ];
}

// Get all .td modules from the module graph
function getTdModules (server: ViteDevServer) {
  return [...server.moduleGraph.idToModuleMap.entries()]
    .filter(([id]) => id.endsWith('.td'))
    .map(([
      , module_,
    ]) => module_);
}

// Full page reload for config changes
function hmrFullReload (server: ViteDevServer): void {
  for (const module_ of getTdModules(server)) {
    server.moduleGraph.invalidateModule(module_);
  }

  server.hot.send({
    type: 'full-reload',
  });
}

// Invalidate all .td modules and trigger HMR
function hmrInvalidateAll (server: ViteDevServer): void {
  const modules = getTdModules(server);
  const updates = modules.map((module_) => {
    server.moduleGraph.invalidateModule(module_);

    return makeHmrUpdate(module_);
  });

  if (0 < updates.length) {
    server.hot.send({
      type: 'update',
      updates,
    });
  }
}

// Build an HMR update payload for a module
function makeHmrUpdate (module_: {
  url: string;
}) {
  return {
    type: 'js-update' as const,
    path: module_.url,
    acceptedPath: module_.url,
    timestamp: Date.now(),
  };
}

// Print vault diagnostics to stderr with severity prefix and location
function printDiagnostics (
  diagnostics: Array<{
    severity: string;
    filepath: string;
    line: number;
    column: number;
    message: string;
    code: string;
  }>,
) {
  for (const diagnostic of diagnostics) {
    const location = `${diagnostic.filepath}:${diagnostic.line}:${diagnostic.column}`;
    const prefix =
      diagnostic.severity === 'error' ? pc.red('error') : pc.yellow('warn');

    console.error(
      `  ${prefix} ${location} ${diagnostic.message} ${pc.dim(`(${diagnostic.code})`)}`,
    );
  }
}
