import fs from 'node:fs';
import path from 'node:path';
import cac from 'cac';
import pc from 'picocolors';
import {
  createLogger, createServer,
} from 'vite';
import {
  buildSite,
} from '../../ssg';
import {
  typedown,
} from '../plugin/vite';
import {
  createPluginContext,
} from '../../lib/plugin-context';
import {
  runGlobalHooks,
} from './global-hooks';

const TAG = pc.bold(pc.cyan('[typerighter]'));

export function cli () {
  runGlobalHooks();

  const program = cac('typerighter');

  process.on('uncaughtException', (error) => {
    handleError('runtime', error);
  });

  process.on('unhandledRejection', (error) => {
    handleError(
      'runtime',
      error instanceof Error ? error : new Error(String(error)),
    );
  });

  program
    .command('[root]', 'Start dev server')
    .alias('dev')
    .option('--port <port>', 'Port to listen on')
    .option('--host', 'Expose to network')
    .option('--fresh', 'Skip loading and saving incremental cache')
    .option('--verbose', 'Print version and build info')
    .action(
      async (
        root: string | undefined,
        options: {
          port?: number;
          host?: boolean;
          fresh?: boolean;
          verbose?: boolean;
        },
      ) => {
        if (options.verbose) {
          console.log(
            `${TAG} cli v${__VERSION__} (built ${__BUILD_TIMESTAMP__})\n`,
          );
        }

        if (options.fresh) {
          process.env.TYPEDOWN_NO_CACHE = '1';
        }

        const server = await createServer({
          root: resolveRoot(root),
          // Skip configFile so user's vite.config.ts does not duplicate the typedown plugin
          configFile: false,
          plugins: [typedown()],
          customLogger: createFilteredLogger(),
          server: {
            port: options.port !== undefined ? Number(options.port) : undefined,
            strictPort: options.port !== undefined,
            host: options.host,
          },
        });

        await server.listen();
        server.printUrls();
      },
    );

  program
    .command('build [root]', 'Build for production')
    .option('--outDir <dir>', 'Output directory', {
      default: 'dist',
    })
    .option('--base <path>', 'Base public path')
    .option('--fresh', 'Skip loading and saving incremental cache')
    .option('--verbose', 'Print version and build info')
    .action(
      async (
        root: string | undefined,
        options: {
          outDir: string;
          base?: string;
          fresh?: boolean;
          verbose?: boolean;
        },
      ) => {
        if (options.fresh) process.env.TYPEDOWN_NO_CACHE = '1';
        if (options.verbose) process.env.TYPEDOWN_VERBOSE = '1';

        const context = createPluginContext(resolveRoot(root), {
          verbose: options.verbose,
        });

        if (options.verbose) await printVersionInfo(context);

        try {
          await buildSite(context, {
            outDir: options.outDir,
            base: options.base,
          });
        } finally {
          context.dispose();
        }

        process.exit(0);
      },
    );

  program
    .command('setup-editor [editor]', 'Set up editor for Typedown')
    .action(async (editor: string | undefined) => {
      const {
        setupEditor,
      } = await import('./setup-editor');

      await setupEditor(editor);
    });

  program
    .command('update [root]', 'Update typerighter and editor plugins')
    .action(async (root: string | undefined) => {
      const {
        update,
      } = await import('./update');

      await update(resolveRoot(root));
    });

  program
    .command('init [root]', 'Scaffold a new project')
    .option('--name <name>', 'Project name')
    .option('--title <title>', 'Site title')
    .option('--description <description>', 'Site description')
    .option('--yes', 'Skip confirmation for existing projects')
    .action(
      async (
        root: string | undefined,
        options: {
          name?: string;
          title?: string;
          description?: string;
          yes?: boolean;
        },
      ) => {
        const {
          initialize,
        } = await import('./init');

        await initialize(resolveRoot(root), options);
      },
    );

  program
    .command('preview [root]', 'Preview production build')
    .option('--port <port>', 'Port to listen on')
    .action(
      async (
        root: string | undefined,
        options: {
          port?: number;
        },
      ) => {
        const resolvedRoot = resolveRoot(root);
        const context = createPluginContext(resolvedRoot);

        try {
          const vaultContext = await context.getVaultContext();
          const config = await vaultContext.getConfig();
          const basePath = config.basePath;

          const {
            preview,
          } = await import('vite');
          const server = await preview({
            root: resolvedRoot,
            base: basePath,
            preview: {
              port:
                options.port !== undefined ? Number(options.port) : undefined,
            },
          });

          server.printUrls();
        } finally {
          context.dispose();
        }
      },
    );

  program
    .command('check [root]', 'Check vault for errors')
    .option('--fix', 'Auto-fix formatting issues')
    .option('--verbose', 'Print version and build info')
    .action(
      async (
        root: string | undefined,
        options: {
          fix?: boolean;
          verbose?: boolean;
        },
      ) => {
        if (options.verbose) process.env.TYPEDOWN_VERBOSE = '1';

        const context = createPluginContext(resolveRoot(root), {
          verbose: options.verbose,
        });

        if (options.verbose) await printVersionInfo(context);

        const {
          logger,
        } = context;

        try {
          logger.start('Checking vault...');
          const vaultContext = await context.getVaultContext();
          const report = await vaultContext.checkVault();

          for (const diagnostic of report.diagnostics) {
            if (diagnostic.severity === 'error') {
              logger.error(
                `${diagnostic.filepath}:${diagnostic.line}:${diagnostic.column} ${diagnostic.message} (${diagnostic.code})`,
              );
            } else {
              logger.warn(
                `${diagnostic.filepath}:${diagnostic.line}:${diagnostic.column} ${diagnostic.message} (${diagnostic.code})`,
              );
            }
          }

          if (options.fix && 0 < report.warningCount) {
            const config = await vaultContext.getConfig();
            const files = await vaultContext.listFiles();
            let fixedCount = 0;

            for (const filepath of files) {
              const result = await vaultContext.formatFile(filepath);

              if (result.changed) {
                const fullPath = path.resolve(config.rootDir, filepath);

                fs.writeFileSync(fullPath, result.content);
                fixedCount++;
              }
            }

            if (0 < fixedCount) {
              logger.success(`Fixed ${fixedCount} file(s)`);
            }
          }

          const summary = `${report.fileCount} files checked, ${report.errorCount} error(s), ${report.warningCount} warning(s)`;

          if (0 < report.errorCount) {
            logger.error(summary);
            process.exit(1);
          } else {
            logger.success(summary);
          }
        } finally {
          context.dispose();
        }
      },
    );

  program.help();
  program.version(__VERSION__);

  program.parse();
}

// Vite logger that filters noisy messages
function createFilteredLogger () {
  const logger = createLogger();
  const originalInfo = logger.info.bind(logger);

  logger.info = (message: string, options?: {
    timestamp?: boolean;
  }) => {
    if (message.includes('injected env')) return;
    originalInfo(message, options);
  };

  return logger;
}

function handleError (command: string, error: unknown): never {
  const message = error instanceof Error ? error.message : String(error);

  console.error(`\n${TAG} ${pc.red(`${command} failed`)}\n`);
  console.error(pc.red(message));

  if (
    error instanceof Error
    && error.stack
    && process.env.TYPEDOWN_VERBOSE === '1'
  ) {
    console.error(pc.dim(error.stack));
  }

  console.error('');
  process.exit(1);
}

async function printVersionInfo (context: ReturnType<typeof createPluginContext>) {
  const vaultContext = await context.getVaultContext();
  const rpcVersion = await vaultContext.rpc.getVersion();

  console.log(`${TAG} cli v${__VERSION__} (built ${__BUILD_TIMESTAMP__})`);
  console.log(`${TAG} rpc v${rpcVersion}`);
  console.log('');
}

function resolveRoot (root: string | undefined): string {
  return path.resolve(root ?? process.cwd());
}
