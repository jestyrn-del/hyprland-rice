vim.g.mapleader = " "
local opt = vim.opt
opt.number = true
opt.cursorline = true
opt.termguicolors = true
opt.ignorecase = true
opt.smartcase = true
opt.splitright = true
opt.splitbelow = true
opt.signcolumn = "yes"
opt.scrolloff = 6
opt.expandtab = true
opt.shiftwidth = 4
opt.tabstop = 4
opt.smartindent = true
opt.completeopt = { "menu", "menuone", "noselect" }
opt.laststatus = 3
opt.showmode = false
opt.statusline = "  %{%mode() ==# 'n' ? 'NORMAL' : mode()%}  │  %<%f %m%r%= %y  %l:%c  ·  %p%%  "
opt.fillchars = { eob = " " }
opt.updatetime = 300

local bg, panel, text = "#101620", "#1b2635", "#e4edf7"
local mint, blue, mauve = "#6ce1ca", "#90baff", "#c7a6ff"
local gold, red, muted = "#f4cb86", "#ff9aab", "#9cacc1"
local colors = {
    Normal = { fg = text, bg = bg }, NormalFloat = { fg = text, bg = panel },
    FloatBorder = { fg = mint, bg = panel }, WinSeparator = { fg = "#34495d" },
    CursorLine = { bg = panel }, LineNr = { fg = "#788da6" },
    CursorLineNr = { fg = mint, bold = true }, SignColumn = { bg = bg },
    StatusLine = { fg = mint, bg = panel, bold = true },
    Visual = { bg = "#34495d" }, Search = { fg = bg, bg = gold },
    Pmenu = { fg = text, bg = panel }, PmenuSel = { fg = bg, bg = mint },
    Comment = { fg = muted, italic = true }, Statement = { fg = mauve },
    Identifier = { fg = text }, Function = { fg = blue }, Type = { fg = mint },
    Constant = { fg = gold }, String = { fg = "#90dfa7" }, PreProc = { fg = mauve },
    Special = { fg = mint }, DiagnosticError = { fg = red },
    DiagnosticWarn = { fg = gold }, DiagnosticInfo = { fg = blue }, DiagnosticHint = { fg = mint },
}
for name, spec in pairs(colors) do
    vim.api.nvim_set_hl(0, name, spec)
end

local map = vim.keymap.set
map("n", "<leader>w", "<cmd>write<cr>", { desc = "Сохранить" })
map("n", "<leader>e", "<cmd>Explore<cr>", { desc = "Файлы" })
map("n", "<leader>d", vim.diagnostic.open_float, { desc = "Пояснение диагностики" })
vim.diagnostic.config({
    severity_sort = true,
    float = { border = "rounded", source = true },
    virtual_text = { spacing = 3, prefix = "●" },
})

local group = vim.api.nvim_create_augroup("Rice", { clear = true })
local web = { "javascript", "javascriptreact", "typescript", "typescriptreact" }
vim.api.nvim_create_autocmd("FileType", {
    group = group, pattern = web,
    callback = function()
        vim.bo.shiftwidth, vim.bo.tabstop = 2, 2
    end,
})

if vim.fn.has("nvim-0.11") == 0 then
    vim.notify("Для LSP нужен Neovim 0.11 или новее", vim.log.levels.WARN)
    return
end

local csharp = vim.fn.exepath("csharp-ls")
if csharp == "" then
    csharp = vim.fn.expand("~/.dotnet/tools/csharp-ls")
end
local servers = {
    ts_ls = {
        cmd = { "typescript-language-server", "--stdio" },
        filetypes = web,
        root_markers = { "tsconfig.json", "jsconfig.json", "package.json", ".git" },
        init_options = { hostInfo = "neovim" },
    },
    csharp_ls = {
        cmd = { csharp }, filetypes = { "cs" },
        root_dir = function(buf, on_dir)
            local function project(name)
                return name:match("%.slnx?$") or name:match("%.csproj$")
            end
            on_dir(vim.fs.root(buf, project) or vim.fs.root(buf, ".git") or vim.fn.getcwd())
        end,
    },
    rust_analyzer = {
        cmd = { "rust-analyzer" }, filetypes = { "rust" },
        root_markers = { "Cargo.toml", "rust-project.json", ".git" },
        settings = { ["rust-analyzer"] = { cargo = { allFeatures = false } } },
    },
}

vim.api.nvim_create_autocmd("LspAttach", {
    group = group,
    callback = function(event)
        local client = vim.lsp.get_client_by_id(event.data.client_id)
        if client and client:supports_method("textDocument/completion") then
            vim.lsp.completion.enable(true, client.id, event.buf, { autotrigger = true })
            map("i", "<C-Space>", vim.lsp.completion.get, { buffer = event.buf })
        end
        local function bind(key, action, desc)
            map("n", key, action, { buffer = event.buf, desc = desc })
        end
        bind("gd", vim.lsp.buf.definition, "Определение")
        bind("gr", vim.lsp.buf.references, "Использования")
        bind("K", vim.lsp.buf.hover, "Документация")
        bind("<leader>r", vim.lsp.buf.rename, "Переименовать")
        bind("<leader>a", vim.lsp.buf.code_action, "Действия")
        bind("<leader>f", function()
            vim.lsp.buf.format({ bufnr = event.buf, timeout_ms = 5000 })
        end, "Форматировать через LSP")
    end,
})

for name, spec in pairs(servers) do
    if vim.fn.executable(spec.cmd[1]) == 1 then
        vim.lsp.config(name, spec)
        vim.lsp.enable(name)
    end
end
