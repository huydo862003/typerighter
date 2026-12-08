import {
  execSync,
} from 'node:child_process';
import fs from 'node:fs/promises';
import {
  existsSync,
} from 'node:fs';
import path from 'node:path';
import {
  log, outro,
} from '@clack/prompts';
import {
  type PluginManager,
} from '../types';
import {
  commandExists,
} from '../utils/command-exists';

// Reads init.lua / init.vim to identify which plugin manager the user has installed
export async function detectNeovimPluginManager (
  configDirectory: string,
): Promise<PluginManager> {
  try {
    const initializeLua = await fs.readFile(
      path.join(configDirectory, 'init.lua'),
      'utf-8',
    );

    if (
      initializeLua.includes('require("lazy')
      || initializeLua.includes('require(\'lazy')
      || initializeLua.includes('require("lazy.nvim')
      || initializeLua.includes('folke/lazy.nvim')
    )
      return 'lazy.nvim';

    if (initializeLua.includes('MiniDeps') || initializeLua.includes('mini.deps'))
      return 'mini.deps';

    if (initializeLua.includes('packer') || initializeLua.includes('wbthomason/packer.nvim'))
      return 'packer.nvim';
  } catch {
    // No init.lua
  }

  try {
    const initializeVim = await fs.readFile(
      path.join(configDirectory, 'init.vim'),
      'utf-8',
    );

    if (initializeVim.includes('call plug#begin') || initializeVim.includes('Plug '))
      return 'vim-plug';

    if (initializeVim.includes('packer')) return 'packer.nvim';
  } catch {
    // No init.vim
  }

  if (existsSync(path.join(configDirectory, 'lazy-lock.json')))
    return 'lazy.nvim';

  return 'unknown';
}

// Verifies `nvim` is in PATH and that it is actually Neovim, not an alias to something else
export function detectNvimBinary (): string | undefined {
  if (!commandExists('nvim')) return undefined;

  try {
    const output = execSync('nvim --version', {
      encoding: 'utf-8',
      stdio: [
        'ignore',
        'pipe',
        'ignore',
      ],
    });

    return output.trimStart().startsWith('NVIM v') ? 'nvim' : undefined;
  } catch {
    return undefined;
  }
}

// Generates the Lua snippet the user should add to their config for the detected plugin manager
export function generateNeovimSnippet (pluginManager: PluginManager): string {
  switch (pluginManager) {
    case 'mini.deps':
      return `MiniDeps.add("huydo862003/typerighter")
local base = vim.fn.stdpath("data") .. "/site/pack/deps/opt/typerighter/editors/nvim"
vim.opt.runtimepath:prepend(base)
vim.filetype.add({ extension = { td = "typedown" } })
for _, f in ipairs(vim.fn.glob(base .. "/plugin/*.lua", false, true)) do
  vim.cmd.source(f)
end`;

    case 'packer.nvim':
      return `use {
  "huydo862003/typerighter",
  tag = "v${__VERSION__}",
  config = function()
    local base = vim.fn.stdpath("data") .. "/site/pack/packer/opt/typerighter/editors/nvim"
    vim.opt.runtimepath:prepend(base)
    vim.filetype.add({ extension = { td = "typedown" } })
    for _, f in ipairs(vim.fn.glob(base .. "/plugin/*.lua", false, true)) do
      vim.cmd.source(f)
    end
  end,
}`;

    case 'vim-plug':
      return `" In your init.vim, inside plug#begin/plug#end:
Plug 'huydo862003/typerighter', { 'tag': 'v${__VERSION__}' }

" After plug#end, add:
lua << EOF
local base = vim.fn.stdpath("data") .. "/plugged/typerighter/editors/nvim"
vim.opt.runtimepath:prepend(base)
vim.filetype.add({ extension = { td = "typedown" } })
for _, f in ipairs(vim.fn.glob(base .. "/plugin/*.lua", false, true)) do
  vim.cmd.source(f)
end
EOF`;

    // lazy.nvim and unknown both use the lazy.nvim format
    default:
      return `{
  "huydo862003/typerighter",
  tag = "v${__VERSION__}",
  lazy = false,
  submodules = false,
  init = function()
    local base = vim.fn.stdpath("data") .. "/lazy/typerighter/editors/nvim"
    vim.opt.runtimepath:prepend(base)
    vim.filetype.add({ extension = { td = "typedown" } })
    for _, f in ipairs(vim.fn.glob(base .. "/plugin/*.lua", false, true)) do
      vim.cmd.source(f)
    end
  end,
}`;
  }
}

// Resolves the Neovim config directory, checking XDG, standard, and Windows paths
export function resolveNeovimConfigDirectory (): string | undefined {
  const xdg = process.env.XDG_CONFIG_HOME;
  const home = process.env.HOME ?? process.env.USERPROFILE ?? '~';
  const candidates = [
    xdg ? path.join(xdg, 'nvim') : undefined,
    path.join(home, '.config', 'nvim'),
    process.platform === 'win32'
      ? path.join(home, 'AppData', 'Local', 'nvim')
      : undefined,
  ].filter(Boolean) as string[];

  return candidates.find((directory) => existsSync(directory));
}

// Tries to auto-configure and install, falling back to printing the config snippet
export async function setupNeovim (): Promise<void> {
  const configDirectory = resolveNeovimConfigDirectory();

  if (!configDirectory) {
    log.error('Could not find Neovim config directory');
    log.info('Create ~/.config/nvim/ and try again, or set up manually:');
    log.info('  https://github.com/huydo862003/typerighter#neovim');
    process.exit(1);
  }

  const pluginManager = await detectNeovimPluginManager(configDirectory);

  log.info(`Neovim config: ${configDirectory}`);
  log.info(
    `Plugin manager: ${pluginManager === 'unknown' ? 'not detected' : pluginManager}`,
  );

  if (await isAlreadyConfigured(configDirectory)) {
    log.info('typerighter already in Neovim config');
    triggerHeadlessInstall(pluginManager);
    outro('Neovim plugin installed.');

    return;
  }

  switch (pluginManager) {
    case 'lazy.nvim':
      // lazy.nvim users keep specs in lua/plugins/*.lua, never append to init.lua
      if (await writeLazyPluginFile(configDirectory)) {
        triggerHeadlessInstall(pluginManager);
        outro('Neovim plugin installed.');

        return;
      }
      break;

    case 'mini.deps':
      // mini.deps configs are inline in init.lua
      if (await appendToInitializeLua(configDirectory, pluginManager)) {
        log.info('Restart Neovim to load the plugin.');
        outro('Neovim plugin configured.');

        return;
      }
      break;

    case 'packer.nvim':
      if (await appendToInitializeLua(configDirectory, pluginManager)) {
        triggerHeadlessInstall(pluginManager);
        outro('Neovim plugin installed.');

        return;
      }
      break;

    case 'vim-plug':
    case 'unknown':
      // vim-plug uses init.vim (can't safely append Lua), unknown is too risky
      break;
  }

  // Fallback: print the snippet for the user to paste manually
  const snippet = generateNeovimSnippet(pluginManager);

  log.step('Add this to your Neovim config:\n');
  console.log(snippet);
  console.log('');

  outro('Neovim setup instructions printed above.');
}

// Append the config snippet to init.lua (safe for mini.deps and packer)
async function appendToInitializeLua (
  configDirectory: string,
  pluginManager: PluginManager,
): Promise<boolean> {
  const initializeLuaPath = path.join(configDirectory, 'init.lua');

  try {
    const snippet = generateNeovimSnippet(pluginManager);

    await fs.appendFile(initializeLuaPath, `


-- typerighter
${snippet}
`);
    log.success('Added typerighter to init.lua');

    return true;
  } catch {
    return false;
  }
}

// Check if typerighter is already configured anywhere in the Neovim config
async function isAlreadyConfigured (configDirectory: string): Promise<boolean> {
  // Check init.lua and init.vim
  for (const file of [
    'init.lua',
    'init.vim',
  ]) {
    try {
      const content = await fs.readFile(path.join(configDirectory, file), 'utf-8');

      if (content.includes('huydo862003/typerighter')) return true;
    } catch {
      // File doesn't exist
    }
  }

  // Check lua/plugins/ directory (lazy.nvim convention)
  try {
    const pluginsDirectory = path.join(configDirectory, 'lua', 'plugins');
    const files = await fs.readdir(pluginsDirectory);

    for (const file of files) {
      if (!file.endsWith('.lua')) continue;

      const content = await fs.readFile(path.join(pluginsDirectory, file), 'utf-8');

      if (content.includes('huydo862003/typerighter')) return true;
    }
  } catch {
    // No lua/plugins/ directory
  }

  return false;
}

// Run headless nvim to sync plugins
function triggerHeadlessInstall (pluginManager: PluginManager): void {
  let command: string | undefined;

  switch (pluginManager) {
    case 'lazy.nvim':
      command = 'nvim --headless "+Lazy! sync" +qa';
      break;
    case 'packer.nvim':
      command = 'nvim --headless -c "autocmd User PackerComplete quitall" -c "PackerSync"';
      break;
    case 'vim-plug':
      command = 'nvim --headless +PlugInstall +qa';
      break;
    default:
      return;
  }

  log.info('Running Neovim headless install...');

  try {
    execSync(command, {
      stdio: 'inherit',
    });

    log.success('Neovim plugin synced');
  } catch {
    log.warn('Headless install failed. Open Neovim and sync manually.');
  }
}

// Write a standalone plugin spec file for lazy.nvim (lua/plugins/typerighter.lua)
async function writeLazyPluginFile (configDirectory: string): Promise<boolean> {
  const pluginsDirectory = path.join(configDirectory, 'lua', 'plugins');
  const targetPath = path.join(pluginsDirectory, 'typerighter.lua');

  // Only write if the lua/plugins/ directory exists (standard lazy.nvim layout)
  if (!existsSync(pluginsDirectory)) return false;

  try {
    const snippet = generateNeovimSnippet('lazy.nvim');

    await fs.writeFile(targetPath, `return ${snippet}\n`);
    log.success('Created lua/plugins/typerighter.lua');

    return true;
  } catch {
    return false;
  }
}
