# Kestrum's hidden, deterministic screenshots, written to docs/verification/ui_<scene>.png.
#
#   .\scripts\capture_ui.ps1                  the tour: every main screen, in under a minute
#   .\scripts\capture_ui.ps1 -Scenes a,b      only the named scenes
#
# The tour is the complete tracked set, so it removes any other ui_*.png when it succeeds.
# Scenes that play out a long campaign first (midgame_*, observer_developed, observer_log,
# diplomacy_relations) take minutes and must stay out of it.
param(
    [string[]]$Scenes,
    [int]$Frames = 12,
    [int]$WindowWidth = 1920,
    [int]$WindowHeight = 1080,
    [switch]$Fullscreen,
    [switch]$SkipBuild,
    [switch]$ShowOutput
)

$ErrorActionPreference = "Stop"
$tourScenes = @(
    # Start
    "title", "production_setup", "tutorial_world",
    # Map
    "m03_early_fog", "m03_country", "m03_westmere", "m03_riverfold_major", "production_world",
    "m02_routes_dismissed", "overview_siege", "region_contested", "m02_map_key",
    "mode_political", "mode_supply", "mode_military", "busy_season", "high_contrast",
    # Armies and places
    "world_move_queued", "army_cutoff", "army_people", "context_place", "context_army_recruit",
    "context_build_choices", "settlement_overview", "settlement_focus",
    # Battles and sieges
    "siege_region", "siege_orders", "battle_campaign_pending", "battle_scene_demo", "battle_campaign_aftermath",
    # People and records
    "founder_career", "households", "succession", "history_records", "notification_details",
    # Kingdoms and utilities
    "diplomacy_peace_response", "menu", "settings", "help", "save_list"
)
$tour = -not $Scenes
if ($tour) { $Scenes = $tourScenes }

$gameDir = Split-Path -Parent $PSScriptRoot
$outputDir = Join-Path $gameDir "docs\verification"
$shared = Join-Path (Split-Path -Parent $gameDir) "macroquad-toolkit\scripts\capture_ui.ps1"
& $shared -GameDir $gameDir -Prefix "KESTRUM" -Scenes $Scenes -Frames $Frames `
    -WindowWidth $WindowWidth -WindowHeight $WindowHeight -OutputDir "docs\verification" `
    -TimeoutSeconds $(if ($tour) { 60 } else { 300 }) `
    -SkipBuild:$SkipBuild -Fullscreen:$Fullscreen -ShowOutput:$ShowOutput
if (-not $?) { exit 1 }

if ($tour) {
    $kept = $Scenes | ForEach-Object { "ui_$_.png" }
    Get-ChildItem -LiteralPath $outputDir -Filter "ui_*" -File |
        Where-Object { $_.Name -notin $kept } |
        Remove-Item -Force
}
