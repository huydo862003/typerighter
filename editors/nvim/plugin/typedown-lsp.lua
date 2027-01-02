if vim.g.typedown_lsp_loaded then return end
vim.g.typedown_lsp_loaded = true

local release = require("typedown.release")

-- Resolve the LSP binary, downloading it if necessary.
-- Returns the binary path, or nil if it could not be resolved.
-- Pick the newer binary between target/debug and target/release
local function get_newer_local_binary(root, name)
  local debug_path = root .. "/target/debug/" .. name
  local release_path = root .. "/target/release/" .. name
  local debug_stat = vim.uv.fs_stat(debug_path)
  local release_stat = vim.uv.fs_stat(release_path)
  if debug_stat and release_stat then
    return (debug_stat.mtime.sec >= release_stat.mtime.sec) and debug_path or release_path
  end
  if debug_stat then return debug_path end
  if release_stat then return release_path end
  return nil
end

local function resolve_lsp_binary()
  if vim.g.typedown_dev then
    return get_newer_local_binary(release.repo_root(), "typedown-lsp")
  end

  -- Prefer Nix-provided binary if available
  local nix_binary = vim.fn.exepath("typedown-lsp")
  if nix_binary ~= "" then
    return nix_binary
  end

  local tag, version = release.release_tag()

  -- Artifact naming: typedown-lsp-{version}-{os}-{arch}[.exe]
  local os_arch, err = release.os_arch()
  if not os_arch then
    vim.notify("[typedown] Unsupported platform: " .. err, vim.log.levels.ERROR)
    return nil
  end
  local ext = os_arch:find("^windows") and ".exe" or ""
  local artifact = "typedown-lsp-" .. version .. "-" .. os_arch .. ext

  local cache_dir = release.cache_dir(version)
  local binary = cache_dir .. "/" .. artifact

  if vim.uv.fs_stat(binary) then
    return binary
  end

  vim.fn.mkdir(cache_dir, "p")
  vim.notify("[typedown] Downloading typedown-lsp " .. version .. "...", vim.log.levels.INFO)

  local url = release.release_base_url(tag) .. "/" .. artifact
  local ok, download_err = release.download(url, binary)
  if not ok then
    vim.notify("[typedown] Download failed: " .. download_err, vim.log.levels.ERROR)
    return nil
  end

  vim.uv.fs_chmod(binary, 493) -- 0755
  return binary
end

local binary = resolve_lsp_binary()

-- Parse a select answer: accepts 1-based index or exact choice value
local function parse_select_answer(input, choices)
  local trimmed = vim.trim(input)
  local index = tonumber(trimmed)
  if index and index >= 1 and index <= #choices and math.floor(index) == index then
    return choices[index]
  end
  for _, choice in ipairs(choices) do
    if choice == trimmed then
      return choice
    end
  end
  return nil
end

-- Generic interactive prompt resolver for typerighter commands
-- Supports numbered select (1,2,3 or exact value), validation roundtrip, and going back to edit previous steps
local function resolve_prompts_and_execute(cmd, ctx)
  local args = cmd.arguments and cmd.arguments[1]
  if not args then return end

  local prompts = args.prompts or {}
  local answers = {}

  local function run_step(step)
    if step > #prompts then
      for _, prompt in ipairs(prompts) do
        args[prompt.field] = answers[prompt.field]
      end
      args.prompts = nil
      local client = vim.lsp.get_client_by_id(ctx.client_id)
      if client then
        client.request("workspace/executeCommand", {
          command = cmd.command,
          arguments = cmd.arguments,
        })
      end
      return
    end

    local prompt = prompts[step]
    local back_hint = step > 1 and " (empty to go back)" or ""

    if prompt.kind == "input" then
      local default = answers[prompt.field] or prompt.default or ""
      local input_opts = { prompt = prompt.prompt .. back_hint .. " ", default = default }
      if prompt.field == "filename" and args.sourceUri then
        local source_dir = vim.fn.fnamemodify(vim.uri_to_fname(args.sourceUri), ":h")
        _G._typedown_complete_filenames = function(arg_lead)
          local pattern = source_dir .. "/" .. (arg_lead or "") .. "*"
          local matches = vim.fn.glob(pattern, false, true)
          local results = {}
          local prefix = source_dir .. "/"
          for _, match in ipairs(matches) do
            if match:sub(1, #prefix) == prefix then
              table.insert(results, match:sub(#prefix + 1))
            end
          end
          return results
        end
        input_opts.completion = "customlist,v:lua._typedown_complete_filenames"
      end
      vim.ui.input(input_opts, function(value)
        if value == nil then
          if step > 1 then
            run_step(step - 1)
          end
          return
        end
        local trimmed = vim.trim(value)
        if trimmed == "" then
          if step > 1 then
            run_step(step - 1)
          else
            vim.notify("Value cannot be empty", vim.log.levels.WARN)
            run_step(step)
          end
          return
        end
        answers[prompt.field] = trimmed
        run_step(step + 1)
      end)
    elseif prompt.kind == "select" then
      local choices = prompt.choices or {}
      local numbered = {}
      for index, choice in ipairs(choices) do
        table.insert(numbered, string.format("%d. %s", index, choice))
      end
      local label = string.format("%s [%s]%s ", prompt.prompt, table.concat(numbered, ", "), back_hint)
      local default = answers[prompt.field] or ""
      vim.ui.input({ prompt = label, default = default }, function(value)
        if value == nil then
          if step > 1 then
            run_step(step - 1)
          end
          return
        end
        if vim.trim(value) == "" and step > 1 then
          run_step(step - 1)
          return
        end
        local resolved = parse_select_answer(value, choices)
        if not resolved then
          vim.notify("Invalid choice. Enter a number (1-" .. #choices .. ") or an exact value.", vim.log.levels.WARN)
          run_step(step)
          return
        end
        answers[prompt.field] = resolved
        run_step(step + 1)
      end)
    else
      run_step(step + 1)
    end
  end

  run_step(1)
end

-- Parse "host:port" into (host, port) components
local function parse_address(line)
  local colon = line:match(".*():")
  if not colon then return nil, nil end
  return line:sub(1, colon - 1), tonumber(line:sub(colon + 1))
end

-- Track spawned server process and its address
local server_job = nil
local server_addr = nil
local server_port = nil

local function start_lsp()
  if not binary then return end

  -- Reuse an existing client if one is already running.
  -- The server handles multiproject via file URIs; root_dir is not used for routing.
  for _, client in ipairs(vim.lsp.get_clients({ name = "typedown-lsp" })) do
    if not client:is_stopped() then
      vim.lsp.buf_attach_client(0, client.id)
      return
    end
  end

  local root = vim.fs.root(0, { "typedown.yaml", "typedown.yml" })
      or vim.fn.fnamemodify(vim.api.nvim_buf_get_name(0), ":h")

  -- Spawn the LSP binary if not already running, read addr:port from stdout
  if not server_job then
    local addr_received = false
    server_job = vim.fn.jobstart({ binary }, {
      stdout_buffered = false,
      on_stdout = function(_, data)
        if not addr_received and data and data[1] and data[1] ~= "" then
          server_addr, server_port = parse_address(data[1])
          addr_received = true
        end
      end,
      on_exit = function()
        server_job = nil
        server_addr = nil
        server_port = nil
      end,
    })
    -- Wait for the address to be printed
    vim.wait(2000, function() return server_port ~= nil end, 10)
    if not server_port then
      vim.notify("[typedown] Failed to get LSP address", vim.log.levels.ERROR)
      return
    end
  end

  vim.lsp.start({
    name = "typedown-lsp",
    cmd = vim.lsp.rpc.connect(server_addr, server_port),
    root_dir = root,
    -- Neovim defaults fileOperations to false
    -- Enabling these lets file managers send workspace/willRenameFiles before renaming .td files,
    -- But there is no truly way to do this :(
    -- See: https://github.com/neovim/neovim/blob/master/runtime/lua/vim/lsp/protocol.lua
    capabilities = vim.tbl_deep_extend("force", vim.lsp.protocol.make_client_capabilities(), {
      workspace = {
        fileOperations = {
          willRename = true,
          didRename = true,
        },
      },
    }),
    handlers = {
      -- After applying a workspace edit
      -- save all modified buffers so the LSP sees the changes via didChange/didOpen
      ["textDocument/rename"] = function(err, result, ctx, config)
        vim.lsp.handlers["textDocument/rename"](err, result, ctx, config)
        if result then
          for _, buf in ipairs(vim.api.nvim_list_bufs()) do
            if vim.api.nvim_buf_is_loaded(buf) and vim.bo[buf].modified then
              vim.api.nvim_buf_call(buf, function() vim.cmd("silent! write") end)
            end
          end
        end
      end,
    },
    -- Route all _typerighter.* commands through the generic prompt resolver
    commands = setmetatable({}, {
      __index = function(_, key)
        if key:find("^_typerighter%.") then
          return resolve_prompts_and_execute
        end
      end,
    }),
  })
end

vim.api.nvim_create_autocmd("FileType", {
  pattern = "typedown",
  callback = function(event)
    start_lsp()

    vim.api.nvim_buf_create_user_command(event.buf, "TypedownFormat", function()
      vim.lsp.buf.format({ name = "typedown-lsp" })
    end, { desc = "Format current typedown file" })

    vim.api.nvim_buf_create_user_command(event.buf, "TypedownLint", function()
      vim.diagnostic.setloclist({ open = true })
    end, { desc = "Show typedown diagnostics in location list" })

    vim.api.nvim_buf_create_user_command(event.buf, "TypedownBacklinks", function()
      local client = vim.lsp.get_clients({ name = "typedown-lsp", bufnr = event.buf })[1]
      if not client then
        vim.notify("[typedown] LSP not attached", vim.log.levels.WARN)
        return
      end
      local uri = vim.uri_from_bufnr(event.buf)
      client.request("workspace/executeCommand", {
        command = "_typerighter.backlinks",
        arguments = { { uri = uri } },
      }, function(err, result)
        if err then
          vim.notify("[typedown] Backlinks failed: " .. err.message, vim.log.levels.ERROR)
          return
        end
        if not result or #result == 0 then
          vim.notify("[typedown] No backlinks found", vim.log.levels.INFO)
          return
        end
        -- Convert LSP locations to quickfix items
        local items = {}
        for _, location in ipairs(result) do
          local path = vim.uri_to_fname(location.uri)
          table.insert(items, {
            filename = path,
            lnum = location.range.start.line + 1,
            col = location.range.start.character + 1,
            text = vim.fn.fnamemodify(path, ":t:r"),
          })
        end
        vim.fn.setqflist({}, " ", { title = "Backlinks", items = items })
        vim.cmd("copen")
      end)
    end, { desc = "Show pages that link to the current file" })

    vim.api.nvim_buf_create_user_command(event.buf, "TypedownForwardLinks", function()
      local client = vim.lsp.get_clients({ name = "typedown-lsp", bufnr = event.buf })[1]
      if not client then
        vim.notify("[typedown] LSP not attached", vim.log.levels.WARN)
        return
      end
      local uri = vim.uri_from_bufnr(event.buf)
      client.request("workspace/executeCommand", {
        command = "_typerighter.forwardLinks",
        arguments = { { uri = uri } },
      }, function(err, result)
        if err then
          vim.notify("[typedown] Forward links failed: " .. err.message, vim.log.levels.ERROR)
          return
        end
        if not result or #result == 0 then
          vim.notify("[typedown] No forward links found", vim.log.levels.INFO)
          return
        end
        -- Convert LSP locations to quickfix items
        local items = {}
        for _, location in ipairs(result) do
          local path = vim.uri_to_fname(location.uri)
          table.insert(items, {
            filename = path,
            lnum = location.range.start.line + 1,
            col = location.range.start.character + 1,
            text = vim.fn.fnamemodify(path, ":t:r"),
          })
        end
        vim.fn.setqflist({}, " ", { title = "Forward Links", items = items })
        vim.cmd("copen")
      end)
    end, { desc = "Show pages that the current file links to" })
  end,
})

vim.api.nvim_create_autocmd("BufEnter", {
  pattern = { "typedown.yaml", "typedown.yml" },
  callback = start_lsp,
})
