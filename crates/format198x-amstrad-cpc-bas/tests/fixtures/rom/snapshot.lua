-- Boots a CPC in MAME and saves its first 64 KB of memory once BASIC is ready
-- and has read one line. capture.rs starts from it.
--
--   OUT=ram464.bin mame cpc464 -skip_gameinfo -video none -sound none \
--     -nothrottle -autoboot_script snapshot.lua
local frames = 0
emu.register_frame_done(function()
  frames = frames + 1
  if frames == 220 then
    manager.machine.natkeyboard:post('10 A=1.5\n')
  elseif frames == 400 then
    local ram = manager.machine.devices[":ram"]
    local file = io.open(os.getenv("OUT"), "wb")
    file:write(emu.item(ram.items["0/m_pointer"]):read_block(0, 65536))
    file:close()
    manager.machine:exit()
  end
end)
