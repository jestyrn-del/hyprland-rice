-- nvim --headless -i NONE -u configs/nvim/init.lua -l tests/editor.lua
for _, plugin in ipairs({ "Hues", "Hipatterns", "Pairs", "Pick", "Surround" }) do
    assert(_G["Mini" .. plugin], plugin)
end
for file, ft in pairs({ ["file.cs"]="cs", ["file.py"]="python", ["file.rs"]="rust",
    ["file.js"]="javascript", ["file.jsx"]="javascriptreact", ["file.tsx"]="typescriptreact" }) do
    assert(vim.filetype.match({filename=file}) == ft, file)
end
for _, key in ipairs({"p", "g", "b", "f"}) do
    assert(vim.fn.maparg(" " .. key, "n") ~= "", key)
end
assert(vim.v.errmsg == "", vim.v.errmsg)
