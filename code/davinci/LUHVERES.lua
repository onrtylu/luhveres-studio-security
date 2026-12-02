-- LUHVERES for DaVinci Resolve
-- Colors the clips of the open timeline by their LUHVERES markers:
--   green marker  (kept)    -> Green clip
--   red marker    (dropped) -> Orange clip (Resolve has no red clip color)
--   yellow marker (unsure)  -> Yellow clip
-- The linked audio gets the same color. Clips without a LUHVERES marker are not touched.
-- Writes no files and changes nothing else; running it again is safe.
--
-- How to use: File > Import > Timeline > <your video>_clips.otio, then Workspace > Scripts > LUHVERES.
-- Works in the free version of DaVinci Resolve (tested on 21).

local CLIP_COLOR = { Green = "Green", Red = "Orange", Yellow = "Yellow" }
local NOTE_PREFIXES = { "\226\156\133", "\226\157\140", "\226\154\160" } -- UTF-8 bytes of the check, cross and warning signs
local NAME_PREFIXES = { "KALDI", "ATILDI", "KEPT", "DROPPED" }

local function starts_with(text, prefix)
  return type(text) == "string" and text:sub(1, #prefix) == prefix
end

local function is_luhveres(marker)
  if type(marker) ~= "table" or not CLIP_COLOR[marker.color] then return false end
  for _, p in ipairs(NOTE_PREFIXES) do
    if starts_with(marker.note, p) or starts_with(marker.name, p) then return true end
  end
  for _, p in ipairs(NAME_PREFIXES) do
    if starts_with(marker.name, p) then return true end
  end
  return false
end

local function luhveres_marker(item)
  local first_frame, found = nil, nil
  for frame, marker in pairs(item:GetMarkers() or {}) do
    if is_luhveres(marker) and (first_frame == nil or frame < first_frame) then
      first_frame, found = frame, marker
    end
  end
  return found
end

-- The free version has no Resolve() here; the `resolve` global (or fu:GetResolve()) works.
local app_resolve = resolve or (fu and fu.GetResolve and fu:GetResolve()) or (Resolve and Resolve())
if not app_resolve then
  print("LUHVERES: DaVinci Resolve scripting is not available. Run this from Workspace > Scripts.")
  return
end
local project = app_resolve:GetProjectManager():GetCurrentProject()
local timeline = project and project:GetCurrentTimeline()
if not timeline then
  print("LUHVERES: No open timeline. Import <your video>_clips.otio (File > Import > Timeline), then run this again.")
  return
end

-- 1) Plan first: which video clips carry a LUHVERES marker. Nothing is changed if there are none.
local plan = {}
for track = 1, timeline:GetTrackCount("video") do
  for _, item in ipairs(timeline:GetItemListInTrack("video", track) or {}) do
    local marker = luhveres_marker(item)
    if marker then table.insert(plan, { item = item, color = CLIP_COLOR[marker.color] }) end
  end
end
if #plan == 0 then
  print("LUHVERES: No LUHVERES markers on \"" .. tostring(timeline:GetName()) ..
        "\". Open the timeline imported from <your video>_clips.otio, then run this again.")
  return
end

-- 2) Color the video clips and their linked audio. Older versions without GetLinkedItems: audio clip that starts
--    on the same frame as the video clip (LUHVERES clips never overlap across tracks).
local count = { Green = 0, Orange = 0, Yellow = 0 }
local audio_done, linked_api = 0, true
local color_at_start = {}
for _, p in ipairs(plan) do
  p.item:SetClipColor(p.color)
  count[p.color] = count[p.color] + 1
  color_at_start[p.item:GetStart()] = p.color
  local ok, linked = pcall(function() return p.item:GetLinkedItems() end)
  if ok and type(linked) == "table" then
    for _, other in ipairs(linked) do
      other:SetClipColor(p.color)
      audio_done = audio_done + 1
    end
  else
    linked_api = false
  end
end
if not linked_api then
  for track = 1, timeline:GetTrackCount("audio") do
    for _, item in ipairs(timeline:GetItemListInTrack("audio", track) or {}) do
      local color = color_at_start[item:GetStart()]
      if color then item:SetClipColor(color); audio_done = audio_done + 1 end
    end
  end
end

print(string.format("LUHVERES: colored %d clips: %d kept (green), %d dropped (orange), %d unsure (yellow); %d linked audio clips.",
  #plan, count.Green, count.Orange, count.Yellow, audio_done))
