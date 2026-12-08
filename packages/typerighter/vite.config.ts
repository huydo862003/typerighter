import {
  createRequire,
} from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import {
  defineConfig,
  type Plugin,
} from 'vitest/config';
import {
  buildBuiltinContract,
} from './src/node/ssg/builtin-contract';

const package_ = createRequire(import.meta.url)('./package.json');

// Generate builtin-components.json from the builtin .vue files and emit it into dist/
function emitBuiltinComponentContract (): Plugin {
  let cached: string | undefined;

  return {
    name: 'emit-builtin-component-contract',

    buildStart () {
      cached = JSON.stringify(buildBuiltinContract(), null, 2);
    },

    generateBundle () {
      if (!cached) return;
      this.emitFile({
        type: 'asset',
        fileName: 'builtin-components.json',
        source: cached,
      });
    },
  };
}

// Emit extra CSS files as unresolved manifests into dist
// Consumer builds (Vite) resolve the @imports at their build time
function emitStaticAssets (assets: Record<string, string>): Plugin {
  return {
    name: 'emit-static-assets',
    generateBundle () {
      for (const [
        fileName,
        sourcePath,
      ] of Object.entries(assets)) {
        const fullPath = path.resolve(__dirname, sourcePath);
        const isBinary = /\.(png|jpg|ico|woff2?)$/.test(sourcePath);

        this.emitFile({
          type: 'asset',
          fileName,
          source: isBinary
            ? fs.readFileSync(fullPath)
            : fs.readFileSync(fullPath, 'utf-8'),
        });
      }
    },
  };
}

// Map all files in a directory to { filename: relativePath } entries
function resolveAssetDirectory (directory: string): Record<string, string> {
  const fullPath = path.resolve(__dirname, directory);
  const entries: Record<string, string> = {};

  for (const file of fs.readdirSync(fullPath)) {
    entries[file] = path.join(directory, file);
  }

  return entries;
}

export default defineConfig({
  define: {
    __VERSION__: JSON.stringify(package_.version),
    __BUILD_TIMESTAMP__: JSON.stringify(new Date().toLocaleString()),
  },
  plugins: [
    vue(),
    tailwindcss(),
    emitStaticAssets({
      'math.css': 'src/client/theme-default/styles/math.css',
      'fonts.css': 'src/client/theme-default/styles/fonts.css',
      'typedown.schema.json': 'src/node/assets/typedown.schema.json',
    }),
    emitStaticAssets(resolveAssetDirectory('src/node/assets')),
    emitBuiltinComponentContract(),
  ],
  build: {
    lib: {
      entry: {
        index: path.resolve(__dirname, 'src/index.ts'),
        vite: path.resolve(__dirname, 'src/node/integrations/plugin/index.ts'),
        client: path.resolve(__dirname, 'src/client/index.ts'),
        cli: path.resolve(__dirname, 'src/node/integrations/cli/index.ts'),
        prerenderWorker: path.resolve(__dirname, 'src/node/ssg/prerenderWorker.ts'),
        shared: path.resolve(__dirname, 'src/shared/index.ts'),
        'client/theme-default': path.resolve(__dirname, 'src/client/theme-default/index.ts'),
      },
      formats: ['es'],
    },
    rollupOptions: {
      external: [
        'vite',
        'vue',
        '@vitejs/plugin-vue',
        '@typerighter/rpc-client',
        '@typerighter/rpc-server',
        'shiki',
        'tailwindcss',
        '@tailwindcss/vite',
        '@vueuse/core',
        '@vueuse/shared',
        'picocolors',
        'vue-component-meta',
        'typescript',
        /^node:/,
        /^@typedown\//,
      ],
    },
  },
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src/'),
    },
  },
  test: {
    exclude: [
      'e2e/**',
      'node_modules/**',
    ],
  },
});
