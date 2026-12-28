import path from 'node:path';
import fs from 'node:fs/promises';
import {
  build, type InlineConfig,
} from 'vite';
import {
  typedown,
} from '../integrations/plugin/vite';
import {
  THEME_ID,
  PAGES_ID,
  SITE_DATA_ID,
  SEARCH_INDEX_ID,
} from '../lib/constants';
import {
  generateAppEntry, generateThemeModule,
} from '../lib/virtual-modules';
import {
  resolveUserComponents, type UserComponent,
} from '../lib/component/resolver';
import type {
  PluginContext,
} from '../lib/plugin-context';
import {
  ProgressLogger,
} from './progress';
import {
  prerenderHtmlPages,
} from './prerender';
import {
  buildSitemap, buildRobotsText as buildRobotsText, buildRssFeed, buildLlmsText as buildLlmsText,
} from './seo';
import {
  buildCascadeFilteredItems,
  buildContentTree,
  buildDirectoryListingMap,
  CONTENT_GLOB,
  type ContentSummary,
  type ContentTreeEntry,
  ensureTrailingSlash,
  getIndexUrl,
  getNodeIndexItem,
  contentPath,
  stripLeadingSlash,
} from '@/shared';

export interface BuildOptions {
  /** Output directory for the final build (default: "dist") */
  outDir?: string;
  /** Base public path (default: "/") */
  base?: string;
  /** Additional Vite config overrides */
  viteConfig?: InlineConfig;
}

// Build the site into static HTML files
export async function buildSite (
  context: PluginContext,
  options: BuildOptions = {},
): Promise<void> {
  const {
    root, logger,
  } = context;
  const outDirectory = path.resolve(root, options.outDir ?? 'dist');
  const clientOutDirectory = path.join(outDirectory, '.client');
  const ssrOutDirectory = path.join(outDirectory, '.server');

  // Clear stale output from previous builds
  await fs.rm(outDirectory, {
    recursive: true,
    force: true,
  });

  // 1. Fetch project metadata from the RPC server
  const vaultContext = await context.getVaultContext();

  const [
    config,
    files,
    sidebarItems,
    schemaNames,
  ] = await Promise.all([
    vaultContext.getConfig(),
    vaultContext.listFiles(),
    vaultContext.listSidebar(),
    vaultContext.listSchemas(),
  ]);

  const schemaEntries = await Promise.all(
    schemaNames.map(async (name) => {
      const info = await vaultContext.getSchema(name);

      return [
        name,
        info.properties,
      ] as const;
    }),
  );
  const schemas = Object.fromEntries(schemaEntries);

  // Coerce null -> undefined for optional fields from JSON-RPC
  const origin = config.origin ?? undefined;
  const author = config.author ?? undefined;
  const license = config.license ?? undefined;
  const repo = config.repo ?? undefined;

  const rawBase = options.base ?? config.basePath ?? '/';
  const base = ensureTrailingSlash(rawBase);

  const fullContentItems: ContentSummary[] = sidebarItems.map((item) => ({
    ...item,
    header: {},
  }));
  const contentItems = buildCascadeFilteredItems(fullContentItems);
  const contentTree = buildContentTree(contentItems);
  const fullContentTree = buildContentTree(fullContentItems);
  const siteConfig = JSON.stringify({
    title: config.siteTitle,
    description: config.siteDescription,
    basePath: base,
    origin,
    lang: config.lang,
    rootDir: config.rootDir,
    repo,
    author,
    license,
    nav: config.nav,
  });
  const siteData = JSON.stringify({
    ready: true,
    contentTree,
    fullContentTree,
    schemas,
  });

  // 2. Generate entry files inside the project so Vite can resolve 'typerighter/*' imports
  const temperatureDirectory = path.join(root, 'node_modules', '.typerighter');

  await fs.mkdir(temperatureDirectory, {
    recursive: true,
  });
  const clientEntryPath = path.join(temperatureDirectory, 'client-entry.js');
  const ssrEntryPath = path.join(temperatureDirectory, 'ssr-entry.js');
  const themeModulePath = path.join(temperatureDirectory, 'theme.js');

  const userComponents = await resolveUserComponents(config.components, root);
  const themeModule = generateThemeModule(config.layout ?? undefined, root);

  await Promise.all([
    fs.writeFile(
      clientEntryPath,
      generateAppEntry(
        {
          rootDir: config.rootDir,
          basePath: base,
          origin,
          lang: config.lang,
          siteTitle: config.siteTitle,
          siteDescription: config.siteDescription,
          repo,
          author,
          license,
          nav: config.nav,
          userComponents,
        },
        {
          theme: THEME_ID,
          pages: PAGES_ID,
          siteData: SITE_DATA_ID,
          searchIndex: SEARCH_INDEX_ID,
        },
      ),
    ),
    fs.writeFile(
      ssrEntryPath,
      generateSsrEntry({
        rootDir: config.rootDir,
        siteConfig,
        siteData,
        themeModulePath,
        userComponents,
      }),
    ),
    fs.writeFile(themeModulePath, themeModule),
  ]);

  try {
    const customLogger = context.logger.toViteLogger();

    // 3 & 4. Build client and SSR bundles concurrently
    const bundlePhase = new ProgressLogger(logger, 'Building bundles...');
    const tBundles = performance.now();

    await Promise.all([
      // Client bundle: produces JS/CSS for the browser plus a Vite manifest
      build({
        ...options.viteConfig,
        root,
        base,
        plugins: typedown({
          context: context,
        }),
        customLogger,
        logLevel: 'silent',
        build: {
          ...options.viteConfig?.build,
          outDir: clientOutDirectory,
          manifest: true,
          emptyOutDir: true,
          rollupOptions: {
            ...options.viteConfig?.build?.rollupOptions,
            input: clientEntryPath,
          },
        },
      }),
      // SSR bundle: Node-runnable entry used for pre-rendering
      build({
        ...options.viteConfig,
        root,
        base,
        plugins: typedown({
          context: context,
        }),
        customLogger,
        logLevel: 'silent',
        build: {
          ...options.viteConfig?.build,
          outDir: ssrOutDirectory,
          ssr: ssrEntryPath,
          emptyOutDir: true,
          minify: false,
          sourcemap: false,
        },
      }),
    ]);

    const clientChunks = await fs
      .readdir(path.join(clientOutDirectory, 'assets'))
      .catch(() => [] as string[]);

    const bundlesMs = performance.now() - tBundles;

    bundlePhase.done(`Client (${clientChunks.length} chunks) + SSR`);
    if (process.env.TYPEDOWN_VERBOSE === '1') process.stderr.write(
      `[timing:phase] bundles ${bundlesMs.toFixed(0)}ms\n`,
    );

    // 5. Pre-render each page to a static HTML file
    const pageRoutes = files.map((file) => {
      const withoutExtension = contentPath.stripExtension(file);

      return withoutExtension === 'index' ? '/' : `/${withoutExtension}`;
    });

    // Add directory index pages (root + all subdirectories)
    pageRoutes.push('/');
    collectDirectoryPaths(contentTree.entries, pageRoutes);

    const phase3 = new ProgressLogger(logger, 'Pre-rendering pages...');

    await prerenderHtmlPages({
      ssrEntryPath: path.join(ssrOutDirectory, 'ssr-entry.js'),
      clientOutDir: clientOutDirectory,
      outDir: outDirectory,
      base,
      origin,
      lang: config.lang,
      pageRoutes,
      siteTitle: config.siteTitle,
      author,
      progress: phase3,
    });

    phase3.done(`Pre-rendered ${pageRoutes.length} pages`);

    // 6. Generate sitemap.xml and robots.txt
    const mtimeMap = new Map<string, number>();

    for (const item of sidebarItems) {
      const withoutExtension = contentPath.stripExtension(item.filepath);
      const pageRoute =
        withoutExtension === 'index' ? '/' : `/${withoutExtension}`;

      mtimeMap.set(pageRoute, item.fileMetadata.mtimeSecs);
    }

    // Filter out non-crawlable pages from the sitemap
    const resources = await vaultContext.getFiles(files);
    const nonCrawlableFiles = new Set(
      files.filter((_, index) => resources[index].crawlable === false),
    );
    const crawlableRoutes = pageRoutes.filter((route) => {
      const filepath = route === '/' ? 'index' : stripLeadingSlash(route);

      return !nonCrawlableFiles.has(filepath + '.td') && !nonCrawlableFiles.has(filepath + '.md');
    });
    const sitemap = buildSitemap(crawlableRoutes, base, origin, mtimeMap);
    const writes: Promise<void>[] = [fs.writeFile(path.join(outDirectory, 'sitemap.xml'), sitemap)];

    if (origin !== undefined) {
      writes.push(
        fs.writeFile(
          path.join(outDirectory, 'robots.txt'),
          buildRobotsText(origin, base),
        ),
      );
      writes.push(
        fs.writeFile(
          path.join(outDirectory, 'feed.xml'),
          buildRssFeed(
            sidebarItems,
            base,
            origin,
            config.siteTitle,
            config.siteDescription,
            config.lang,
          ),
        ),
      );
      writes.push(
        fs.writeFile(
          path.join(outDirectory, 'llms.txt'),
          buildLlmsText(
            sidebarItems,
            base,
            origin,
            config.siteTitle,
            config.siteDescription,
          ),
        ),
      );
    }

    await Promise.all(writes);

    // 7. Copy assets to the final output directory
    const clientAssetsDirectory = path.join(clientOutDirectory, 'assets');
    const outAssetsDirectory = path.join(outDirectory, 'assets');

    await fs
      .cp(clientAssetsDirectory, outAssetsDirectory, {
        recursive: true,
      })
      .catch(() => {
        // No assets to copy
      });

    await copyVaultAssets(path.join(root, config.rootDir), outDirectory);

    // 8. Copy public directory to output
    const publicDirectory = path.join(root, config.publicDir);

    await fs
      .cp(publicDirectory, outDirectory, {
        recursive: true,
      })
      .catch(() => {
        // No public directory
      });
  } finally {
    // 8. Clean up intermediate directories
    await Promise.all([
      fs.rm(temperatureDirectory, {
        recursive: true,
        force: true,
      }),
      fs.rm(clientOutDirectory, {
        recursive: true,
        force: true,
      }),
      fs.rm(ssrOutDirectory, {
        recursive: true,
        force: true,
      }),
    ]);
  }

  logger.log(`\nBuild complete. Output: ${outDirectory}`);
}

interface SsrEntryOptions {
  rootDir: string;
  siteConfig: string;
  siteData: string;
  themeModulePath: string;
  userComponents?: UserComponent[];
}

// Collect directory index paths from the content tree for pre-rendering
// Only adds dirs without an index.td (those are already covered by files.map)
function collectDirectoryPaths (
  entries: ContentTreeEntry[],
  paths: string[],
  prefix: string = '',
) {
  for (const entry of entries) {
    if (entry.kind !== 'dir') continue;

    const directoryPath = `${prefix}/${entry.node.name}`;

    if (!getNodeIndexItem(entry.node)) {
      paths.push(getIndexUrl(directoryPath));
    }

    collectDirectoryPaths(entry.node.entries, paths, directoryPath);
  }
}

// Copy non-.td files from vault root to output, preserving structure
async function copyVaultAssets (rootDirectory: string, outDirectory: string): Promise<void> {
  const entries = await fs.readdir(rootDirectory, {
    recursive: true,
    withFileTypes: true,
  });

  const copies = entries
    .filter((entry) => entry.isFile() && !contentPath.isContentFile(entry.name))
    .map(async (entry) => {
      const src = path.join(entry.parentPath, entry.name);
      const relative = path.relative(rootDirectory, src);
      const destination = path.join(outDirectory, relative);

      return fs
        .mkdir(path.dirname(destination), {
          recursive: true,
        })
        .then(() => fs.copyFile(src, destination));
    });

  await Promise.all(copies);
}

// Generate the SSR entry module used for pre-rendering
function generateSsrEntry (options: SsrEntryOptions): string {
  const glob = `/${options.rootDir}/${CONTENT_GLOB}`;
  const parsedConfig = JSON.parse(options.siteConfig);
  const parsedData = JSON.parse(options.siteData);
  const fullContentTree = parsedData.fullContentTree ?? parsedData.contentTree ?? {
    entries: [],
  };
  const directoryListingMap = buildDirectoryListingMap(
    fullContentTree.entries ?? [],
    parsedConfig.title ?? '',
  );
  const siteDataWithListings = JSON.stringify({
    ...parsedData,
    directoryListings: directoryListingMap,
  });

  const userComponents = options.userComponents ?? [];
  const componentImports = userComponents
    .map(
      (component) =>
        `import ${component.name} from ${JSON.stringify(component.absolutePath)};`,
    )
    .join('\n');
  const componentRegistrations = userComponents
    .map(
      (component) =>
        `app.component(${JSON.stringify(component.name)}, ${component.name});`,
    )
    .join('\n');

  const ssrHeader = [
    componentImports,
    'import { createTypedownApp } from \'typerighter/client\';',
  ]
    .filter(Boolean)
    .join('\n');

  return `
${ssrHeader}
import { renderToString } from 'vue/server-renderer';
import { shallowRef } from 'vue';
import theme from ${JSON.stringify(options.themeModulePath)};

const rawPages = import.meta.glob('${glob}', { eager: true });
const prefix = '/${options.rootDir}';
const pages = Object.fromEntries(Object.entries(rawPages).map(([k, v]) => [k.slice(prefix.length), () => Promise.resolve(v)]));
const siteData = shallowRef({ ...${siteDataWithListings}, pages });

export async function createRenderer() {
  const { app, router } = await createTypedownApp({ ...${options.siteConfig}, theme }, { siteData, searchIndex: shallowRef(undefined) });
  ${componentRegistrations}
  return async function render(url) {
    await router.go(url, { replace: true });
    const html = await renderToString(app);
    return { html, pageData: router.route.data };
  };
}
`;
}
