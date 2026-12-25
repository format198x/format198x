-- Boots an MSX in MAME and saves the 64 KB its processor sees, once BASIC is
-- ready. capture.rs starts from it.
--
--   OUT=memory.bin mame hx10 -skip_gameinfo -video none -sound none \
--     -nothrottle -autoboot_script snapshot.lua
local frames = 0
emu.register_frame_done(function()
  frames = frames + 1
  if frames == 500 then
    local space = manager.machine.devices[":maincpu"].spaces["program"]
    local bytes = {}
    for address = 0, 65535 do
      bytes[#bytes + 1] = string.char(space:read_u8(address))
    end
    local file = io.open(os.getenv("OUT"), "wb")
    file:write(table.concat(bytes))
    file:close()
    manager.machine:exit()
  end
end)
