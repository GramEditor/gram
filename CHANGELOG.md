<!-- prettier-ignore-start -->

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Show terminal modes in vim mode indicator
- Add single file view for git diffs (#879) by @joshm998

### Changed

- Update Codeberg RPM Repo docs to reflect code signing update. (#561) (#877) by @topokel

### Fixed

- Fix missing ProjectSearchView key context
- Always change selection in project panel when changing files (#885) by @xmort
- Fix locale detection/parsing (#910) by @zdivelbiss

## [3.8.3] - 2027-01-01

### Fixed

- Improve ctrl+scroll to zoom on touchpads (#891) (#896)
- Make ctrl+scroll to zoom an optional feature (default disabled) (#891) (#896)
- Improve detection of binary files (#886) by @Emilinya
- Fix incorrect height of number fields (zed#67865)
- Improve keymap view layout

## [3.8.2] - 2026-12-29

### Fixed

- Fix invisible text when using subpixel rendering (#892) (#873) by @herald
- Keep the titlebar as it was before entering fullscreen (#882) by @Yo3-Y
- Make image background stable when zooming offset from the center (#895) by @Emilinya
- Fix the hang trace file name including full time zone (#899) by @zdivelbiss

## [3.8.1] - 2026-12-21

### Fixed

- Fix language server config view cycling on scroll (#867)

## [3.8.0] - 2026-12-21

### Added

- Add Helix `z c` keymap to `ScrollCursorCenter` (zed#58660)
- Add Helix keybindings for search and pane switching (zed#51434)
- Add `ctrl+wheel` accessibility zoom support (#802) (#825) by @atheni
- Add `pane::GoToOlderTag` (bound to `ctrl-t`) to vim mode (zed#46002)
- Add actions to open terminal in vertical/horizontal split
- Add debugger session history feature (zed#44298)
- Add documentation note about secureblue Linux by @koru
- Add git blame toggle to gutter context menu (zed#59460)
- Add run and test tasks for Zig
- Add support for JPEG XL (jxl) images (#816) by @Emilinya
- Add support for avif using rav1d, and respect exif orientation (#832) by @xmort and @Emilinya
- Add tree-sitter grammar for INI file support (#647) (#823) by @cpforbes
- Allow to open the keymap.json with a keybinding (zed#45987)
- Cache resolved fonts (zed#65852)
- Detect thermal state and reduce frame rate if critical (zed#45638)
- Initial support for Dev Containers (zed#44442)
- Make title bar pickers render nearby the trigger when mouse-triggered (zed#45361)
- Prewarm cosmic text font match caches (zed#63158)
- Support BGR subpixel layout (zed#55174)
- Support creating Pull Requests on Codeberg (zed#66182)
- Throttle framerate for unfocused windows (zed#52970)
- Zoom images with pinch to zoom on MacOS (#862) by @Emilinya

### Removed

- Remove vendor-specific driver version queries (zed#67404) (#837) by @ognevny
- Removed mermaid diagram support
- Revert use of font cache (#827)

### Changed

- Capitalize "OK" consistently (#861) by @kramo
- Display scope in the Settings UI breadcrumbs (zed#57437)
- Hide docks when workspace is empty (launchpad / welcome screen)
- Improve rendering of pixel art (#847) by @Emilinya
- Make `g i` and `g a` match Helix semantics in Helix mode (zed#57621)
- Swap q/Q in Helix mode to match Helix macro semantics (zed#57622)
- Switch to using zip instead of gzip for minidump
- Unfold folded sections when jumping to location (zed#65217)
- Use WiX 3 to build .msi installers for Windows (#822) by @andrewchon
- Use system-locale-aware formatting for dates and times (#799) (#851) by @zdivelbiss and @liftyrskinnyfists

### Fixed

- Add keepalive to reqwest connections (#857)
- Allow Prettier to read the .editorconfig files of the project when formatting (zed#59149)
- Avoid blocking main thread during git stage/unstage (zed#47806)
- Detect color glyphs from font tables (zed#67539)
- Do not run `git stash list` on every file save (zed#59042)
- Fix "Add Folder to Project" menu hidden on remote projects (zed#47283)
- Fix "cannot seek backward" crash in summaries_for_anchors (zed#49047)
- Fix Settings UI minimum window width (zed#60786)
- Fix Vim visual-block hang at wrapped EOF (zed#66118)
- Fix a panic when git askpass triggers during commit (zed#50057)
- Fix a panic when opening the settings UI (zed#50488)
- Fix autoindent in Zig (#719)
- Fix background window freezes on wayland (zed#53597)
- Fix closed pane items not reopening due to stale preview state (zed#45286)
- Fix cmd.exe quoting when capturing Windows environment (#800) by @DaZhi-the-Revelator
- Fix commands in `development/debugging-crashes.md` by @koru
- Fix crash in Editor::rotate_selections using cursors on nonconsecutive lines (zed#63937)
- Fix crash when closing active item mid-update (zed#61336)
- Fix crash: vim paste panics on editor-copied entire-line selections (zed#49134)
- Fix eslint failing with ERROR_INVALID_NAME on Windows (#831) by @andrewchon
- Fix go to line in multibuffers (zed#57700)
- Fix hover state getting stuck when rapidly hovering over elements (zed#45437)
- Fix hover styles not being applied during layout (zed#43324)
- Fix incorrect json_path for hover_popover_delay
- Fix incorrect transparency blending when using transparent windows (zed#65571)
- Fix infinite loop when inferring outline body range (zed#58536)
- Fix inverted char boundary check causing invalid offsets (zed#47112)
- Fix memory leak when restarting a language server (zed#58866)
- Fix missing LSP metadata after restart (zed#55162)
- Fix missing `doas` for Chimera Linux in `linux.md` by @koru
- Fix more VSCode keybinds on Windows (zed#44684)
- Fix outline filtering always selecting last match (zed#50594)
- Fix pane re-entrancy panic when splitting terminal tabs (zed#45231)
- Fix panic due to stale outline hover selection (zed#55674)
- Fix panic in `text_layout_details` pre layout (zed#55816)
- Fix panic in minimap selection rendering (zed#49692)
- Fix preview pane navigation bug (zed#52871)
- Fix reversed HLSL linear/sRGB transfer functions (zed#57543)
- Fix streamed request bodies being truncated (zed#60314)
- Fix terminal freeze after non zero exit (zed#52520) (#819) by @stickerfield
- Fix the merging of adjacent selection edits (zed#45363)
- Fix title bar spacing when building on the macOS Tahoe SDK (zed#45351)
- Fix typo in `docs/languages/ini.md` and add missing entries in `docs/SUMMARY.md` by @koru
- Fix utf8 slicing panic in `truncate_line` (zed#46914)
- Fix vim/helix's replace action to use grapheme count, not bytes (zed#51776)
- Fix weird UI scaling while resizing the window on Mac OS (#812)
- Fix window background blur for macos27 (#826) by @ognevny
- Fix wsl interop detection failing on some setups (zed#49708)
- Improve error messages when trying to connect to a Windows remote (zed#45084)
- Limit number of saved hang traces to 3 (zed#47674)
- Prevent overwriting window bounds when window is not active (zed#60950)
- Prevent panic when attempting to resolve a breakpoint anchor against the wrong buffer (zed#49893)
- Redirect users to `docs/troubleshooting.md` instead of `docs/development/` page by @koru
- Reset mouse scroll state on FocusOut to prevent large jumps (zed#43841)
- Respect RevealStrategy::NoFocus and Never focus settings (zed#45180)
- Set override_redirect for PopUps (zed#42224)
- Set sqlite pragmas for better performance
- Small tab group performance improvements (zed#41885)
- Snap recomputed padding to the device pixel grid before clamping scroll (zed#62296)
- Stop reading the clipboard on every frame (zed#56075)
- docs: Updated nixd configuration example (#814) by @Yo3-Y
- git_ui: Fix tree view next selection out of bounds (zed#49283)

## [3.7.0] - 2026-12-01

### Added

- Add a status bar toggle to show/hide language server errors. (#795) by @oopsallnaps

### Fixed

- Fix scrolling in lists without smooth scrolling enabled (#789)
- Fix incorrect error logging on successful Windows API calls (#386)
- Layout hack to get remote server list working (#797)
- Don't panic when attempting to delete SSH server out of bounds (zed#51091)
- Fix panic in remote workspaces (zed#50647)
- Adjust remote projects modal (zed#49019)

## [3.6.1] - 2026-11-29

### Fixed

- Fix some build issues with 3.6.0

## [3.6.0] - 2026-11-29

### Added

- Add native SuperHTML support (#746) (#749) by @cyexclam
- Docs: Using xmllint as XML formatter (#634) (#697) by @zetashift
- Add smooth cursor animation (#722) #(731) by @pigeoneer and @krig
- Open a file path in the terminal in the default app with ctrl-alt-click (cmd-alt-click on macOS) by @gahooa

### Fixed

- Second attempt to fix doubled arrays (#738)
- Register KillRingCopy as an action (#745)
- Cleaned up X11 clipboard implementation somewhat (#733) (#750) by @palant
- Drain buffered X11 events after foreground work (zed#62081) (#752) by @wrongsell
- Make the onboarding screen clearer (impl. #260) (#757) by @alex3236
- Use DelayMs controls more consistently in settings (#763) by @ePirat
- Paste from primary selection where appropriate (Linux/FreeBSD) (#773) by @gahooa
- Make context menu entries consistent (#778) by @gahooa
- Update Windows app-icon and app-icon-dev (#774) by @malgreen
- Fix Typst export and watch tasks (#755) by @alex3236
- Fix `failed to load env variables` on Windows (zed#51787) (#776) by @ognevny
- Fix Windows shell detection for uppercase executable names (zed#66387) (#772) by @ognevny
- Improve startup time by using cosmic-text font cache

## [3.5.2] - 2026-11-14

### Changed

- Upgrade wasmtime to 48.0.8
- Upgrade tree-sitter to 0.27.2

### Fixed

- Improve workspace restoration logic when display layout changes (#699) by @jasonmader
- Fix loading extensions compiled with WASIp2 0.2.12 exit-with-code API (#737)
- Fix doubled arrays in LSP settings (#738)

## [3.5.1] - 2026-11-14

### Changed

- Update embedded git binary to 2.56.1 (Mac OS)

### Fixed

- Display user label for task key bindings in which-key popup (#723) by @Yo3-Y
- Fix diacritic positioning using glyph offsets (#721) by @Holbormon
- Fix pasting URLs copied from Safari (#720) by @pcantrell
- Increase default contrast between search match and active match backgrounds (#717)
- Fix tombi LSP path on Windows (#654)
- Fix window activation by another process on Wayland (#726) (#728) by @palant
- Handle text/uri-list clipboard contents on Wayland (#733) (#734) by @palant
- Fix download URL for zk on Windows (#735)

## [3.5.0] - 2026-11-09

### Added

- Add used memory to the language server menu (zed#48226)
- Add path to the language server menu (zed#47037)
- Auto-close parentheses and brackets inside python f-strings
- Add Helix amp jump support to Vim mode (zed#55492)
- Add support for the `zk` zettelkasten/markdown LSP
- Hide bar below title bar menu when there is nothing to put in it (#688) by @zachrammell
- Support submodules and binary files in git diff view (#675) by @Emilinya

### Changed

- Require exec permission for extensions to run `npm info`
- Rename `gram::open_performance_profiler` to `dev::open_profiler`
- UI elements now use the default cursor when hovered (#710) by @kramo

### Fixed

- Support smooth scroll in lists (settings, markdown preview, docs etc.)
- Reset scroll position when navigating in docs
- Show readable version in the language server menu (zed#49835)
- Improve UI of the language server submenu (zed#50160)
- Fix incorrect memory display in the language server menu on Linux (zed#48245)
- Switch to heck for case conversion to fix strange snake casing (#680)
- Don't require extensions to declare chmod +x as an exec capability
- Fix incorrect arguments to tombi TOML LSP after download
- Fix capturing environment in Powershell/Windows (#683) by @ognevny
- Fix helix select next match panic when search wraps around (zed#51642) (#694)
- Fix crash while moving through selections in helix mode (zed#52922) (#694)
- Restore code outline support for diff files (#580) by @jqslr
- Fix Helix amp jump history for short jumps (zed#66141) (#695)
- Fix non-ASCII path:line:column navigation (zed#51238)
- Fix line:column displaying wrong column for non-ASCII (#711)
- Don't unload fonts that can be used as fallback

## [3.4.1] - 2026-10-23

### Fixed

- Build Linux binaries on Ubuntu 24.04
- Fix Linux installation and packaging (#640) by @Usman2

## [3.4.0] - 2026-10-23

### Added

- Add 'open current file' button (#583) by @nicoco
- Add 'refresh git history' button (#575) by @nicoco
- Add Helix "Amp Jump" (g w) feature (zed#43733) (#659) by @yilmazer
- Add Repology notes in docs (#470) by @koru
- Add `completion_menu_item_kind` option to display text icons for completion items. (#623) by @CubeOfShame
- Add code outline support for diff files (#524) by @jqslr
- Add generate shell completions via cli by @ycna07
- Add refs information to commit history views
- Add setting to show pinned tabs in a separate row (zed#46573) (#633) by @kbilkis
- Add setting to wrap tabs onto multiple rows (#643) by @kbilkis
- Add settings-alias support (#581) by @nitbook
- Add side-by-side Git diff view (#565) by @iskrant_x
- Add smart sort for project panel: mod.rs sorts first (#541) by @patchunwrap
- Add support for C23 keyword 'constexpr' (#522) by @mgrave
- Add toggle to enable/disable git hooks + fix running commit-msg hook (#594) by @nicoco
- Add tombi as an LSP and formatter for TOML (#626) (#616) by @psy-q
- Allow disabling 'auto focus on paste' (#487) by @rockisch
- Bundle OpenMoji as emoji fallback (#478)
- Configure debug adapter permissions in language server config view
- Generate color for each commit author
- Handle '#' links in Markdown preview (#514) by @rockisch
- Highlight TODO/NOTE/WARN: comments in builtin languages (#534) by @nitbook
- If a server binary is not found, suggest a command to install it (#485) by @xmort
- Implement clipboard file and image copy for MacOS (#487) by @rockisch
- Language support for Typst via tinymist (#517) by @theDoctor
- Refresh file history view on repository change
- Rework show_tab_bar_buttons setting to allow always showing (#637) by @sir_nacnud

### Removed

- Remove user menu (#465)

### Changed

- Adopt SciActive's human contribution policy (#495) by @helinos, policy by @hperrin
- Clean up formatting in docs (#490) by @koru
- Fit image to view on first paint (#589) by @Emilinya
- Highlight tracked files even when .gitignore ignores everything (#598) by @frafav
- Replace kde-blur protocol with ext-background-effect protocol (#336) (#666) by @ycna07
- Replace protobuf with postcard (#608) by @xmort
- Require permission to download or use extension-provided DAPs
- Require permission to download or use extension-provided LSPs
- Update Zig tree-sitter queries (#553) by @koru
- Update bundled git version to 2.53.0 (Mac OS)
- Update mermaid renderer to improve layout (#476) by @sbuzzard

### Fixed

- SECURITY: Update webpki-root-certs and rustls-webpki to fix eMudhra root certs
- Distinguish between errors better for remove server binary (#521) by @nitbook
- Ensure that SoftWrap being set to None does not cause wrapping (#572) by @nitbook
- Fix Debug Test for Go subtests (zed#53680)
- Fix XDG Desktop menu: rename to gram-editor.desktop (#469) (#474) by @koru
- Fix blurry UI elements when using fractional display scaling (zed#54728)
- Fix compiling extensions with symlinks in the source tree (#494)
- Fix crash in `start_display_link` (zed#50875) (#669)
- Fix diagnostics batches stopping at paths without a worktree (zed#64017)
- Fix double-clicking to maximize window on Mac
- Fix image rendering when image changes size (#604) by @Emilinya
- Fix rerun last debug (zed#58828) (#610) by @rdnvndr
- Fix table test detection in large files (zed#57277)
- Fix window not opening when using GL backend on Linux(#364)(#672) by @ycna07
- Pull in patches for notify crate from Zed
- Raise open file soft limit at startup on Unix (zed#64034)
- Reduce terminal flicker on resize (zed#47195)
- Require language servers from extensions to have full permissions before running (#507)
- Support emitting multiple runnables from a single tree-sitter match (zed#57276)
- When creating new X11WindowState also change `_NET_WM_NAME` property (#548) by @sir_nacnud

## [3.3.0] - 2026-08-25

### Added

- Add `Toggle` actions to all the side panels (#389) by @ycna07
- Show added and deleted line counts per entry and in total in the git panel,
  behind the `git_panel.diff_stats` setting (zed#49519) (zed#58018)
- Add a branch picker filter for all, local, or remote branches (zed#60857)
- Add `git::ToggleFillCommitEditor` to expand the commit editor to fill the
  git panel, bound to `alt-shift-escape` (zed#55043) (zed#55565) (zed#60368)
  (zed#59901)
- Add git history views, both for folders and the current state
- Add action `git:show history`
- Add `GRAM_SYSTEM_EXTENSIONS_DIR` to load system-installed extensions (#459)

### Removed

- Removed (partial) HTML support from the Markdown preview
- Remove avatar fetching from git crate (#388)
- Remove use of private MacOS APIs and drop support for MacOS pre-12 (zed#56315)

### Changed

- Use cosmic-text instead of font-kit for font selection
- Tweaked ferra theme colors (#391) (#399) by @BillyDM
- Make clicking the last commit in the git panel open the history view
- Open commits in an adjacent split and preview tab from the history view

### Fixed

- Fix FsWatcher::add to correctly check watched ancestors on macOS (#406) by @sir_nacnud
- Don't remove window handle from workspace store if another workspace refers to it (#407) by @jasonmader
- Remove mention of LLMs in docs/remote-development (#396) by @mayas
- Downgrade embed-resource to 3.0.9 for Windows compatibility (#390)
- Fix multiple menus entries on some Linux distributions (#394) by @koru
- Fix Gentoo packaging parse errors (#397) by @koru
- Use cfg_select where reasonable (#387) by @ltdk
- Fix stale git status entries left behind when a directory is moved or removed
  (zed#59934)
- Reload git state when a watcher rescan covers a repository (zed#61541)
- Render file names in the git panel on a single line (zed#60862)
- Avoid dropping git repositories during watcher rescans (zed#59976)
- Refresh git state after committing, so the panel no longer lists the
  committed files until the next reload
- Enable the commit button when the editor is empty and a commit message is
  suggested
- Refresh git state after resetting, fetching and pulling, so the panel and
  the ahead/behind counts stay current (zed#60590)
- Use `buffer_font_size` for the commit message editor instead of the smaller
  UI font, and lay the commit container out so it holds up at larger font
  sizes (zed#55233) (zed#60331)
- Size the commit modal from the buffer font it renders in, rather than the
  narrower UI font, so it fits the commit message
- Canonicalize the placement of ambiguous diff hunks, fixing hunks that
  rendered as staged while git had them unstaged (zed#60584)
- Stop Discard Tracked Changes from also discarding unstaged files
  (zed#61608)
- Use a specific label and prompt when reverting a deleted file, rather than
  saying "restore" for modified files too (zed#61554)
- Stop git panel keybindings from intercepting typing in the branch and
  repository selectors (zed#61282)
- Align the commit button back to the right of the commit editor footer
- Pass `.` rather than an empty pathspec when collecting diff stats for the
  repository root, which git rejects
- Don't create text system or wgpu context if headless (#361)
- Improved smooth scrolling support
- Fix incorrect jsonc suffix on jupyter kernels (#365)
- Fix X11 keyboard state synchronization (zed#53903) (#440)
- Fix entry leak in 'expanded_dir_ids' (#463) by @rockisch
- Improved Supertab completion
- Replace deprecated commands in default keymaps (#457) by @ltdk

## [3.2.0] - 2026-07-27

### Changed

- Also look for gram-remote-server in $PATH (#384) by @icewind

### Fixed

- Fix Windows build

## [3.1.0] - 2026-07-26

### Added

- Add [ferra](https://github.com/casperstorm/ferra) and
  [zedokai](https://github.com/slymax/zedokai) themes (#371) by @koru
- Add notes about `ethical-foss/open-slopware` (#376) by @koru
- Add option to hide the title bar (#375) (zed#37428) by @ycna07

### Changed

- Preserve process PATH during shell environment capture (#366) by @dnlzro
- Complete the objc2 rewrite of the Mac gpui platform layer
- Update to rust 1.97
- Upgrade to wgpu 30.0.0

### Fixed

- Disable indirect call validation on Mac OS (#360)
- Update root_path for compatibility with language servers (zed#48587) (#362)
- Register toggle inline values action (zed#58921) (#373)
- Fix emoji rendering on macOS (#378) from @Petrosz007
- Fix npm v12 output deserialization (#381) (zed#60798)
- Fix broken language server settings UI for Node.js (#379)

## [3.0.1] - 2026-06-30

### Added

- Set `GRAM_UPDATE_EXPLANATION` variable for external distributions (#357) by @koru

### Fixed

- Fix missing CGDirectDisplayID method on Mac OS 15 (#359)
- docs: Fix broken link in docs
- docs: Fix vim indent keymap tip

## [3.0.0] - 2026-06-29

### Changed

- Port Mac from custom Metal renderer to using wgpu
- Use cosmic-text for text layout on both Linux and Mac OS
- Upgrade cosmic-text to 0.19
- Switch default system font to DejaVu Sans on Linux
- Backport cosmic-text layout fixes from Zed
- Always display "Return to Onboarding" on Welcome screen
- Gate Prettier download behind allow option in LSP configuration
- Gate NPM package installation behind allow option in LSP configuration

### Added

- Add `editor.line_number_scale` setting for smaller line numbers
- Add support for variable weight fonts to cosmic text system
- Add bold & italic variants to default monospace font (Myna)

### Fixed

- Prevent table cutoff in markdown preview (#332) by @kmkkiii
- Restore launchpad when using CLI without args (#340) by @ycna07
- Build system / CI improvements (#335) by @koru
- Add installation instructions for MSYS2 (#337) by @ognevny
- Fix potential hang when using clipboard on Linux / Wayland (zed#58826) by @dantai
- Handle macOS file open events (#353) by @pixelkarma
- Normalize line endings (#354) by @gluca
- Update settings immediately without relying on FS watcher notification (#334)
- Watch files that don't exist yet by polling (like settings.jsonc) (#334)
- Trigger full rescan when focusing project panel
- Refresh git panel when focused
- Refresh entries for paths whenever active item changes
- Better version handling for debug builds
- Drop git2-rs dependency (zed#53453) (#331) (#234)
- Actually toggle terminal on Toggle action
- Don't generate minidumps unless GRAM_GENERATE_MINIDUMPS is set
- Update to rust 1.96
- Bump UI label line height to 1.125 (+2/16px) (#321)
- Don't enable relative line numbers in multibuffers
- Fix stacked borrows violation in scheduler (zed#56850)
- Use buffer font size for outlines (since they use buffer font)
- Fix check for nixd LSPS (#347)
- Prefer to open in focused window (#350)
- Fix LSP provided by extensions not working in remote sessions (zed#56487)
- Fix loading tasks from extensions
- Make the Minimal keymap a bit less minimal to reduce confusion (#346)
- Fix cmd-e on macOS to behave more like it should (zed#54451)
- Save buffers before debug run (#338)
- Use objc2 for window prompts (zed#59572)
- Fix recent files picker out of sync when containing paths that no longer exist
- Fix traffic light position after appearance changes (Mac) (zed#59712)
- Roto has moved to // for comments in 0.11

## [2.2.0] - 2026-06-08

### Added

- Add a basic picker for recent files (`recent_files::Toggle`)
- Sync kill ring with system clipboard (#216)
- Add option to control kill ring sync (#216)
- Add separate KillLine and KillRingCut (kill-region) actions (#216)
- [Roto][roto] language support
- Add 'View File History' to tab context menu
- Add option to change status bar icon size
- Add option to save edited buffer before a task (#326) by @coma94
- Add actions to move to start and end of larger syntax node (zed#45331)
- Update git2 to 0.21.0 to support SHA-256 object repos (#325) (zed#57587)
- Add action to activate tab by index (`workspace::ActivateTab`)

### Fixed

- Fix nav history when clicking line numbers to jump in multibuffer
- Fix missing app menu button (the sword)
- Fix vim change surrounds for MiniQuotes, MiniBrackets, and AnyQuotes (zed#51067)
- Prefer Mailbox present mode on Wayland to avoid FIFO stalls (#318) (zed#57077)
- Fall back to poll watcher if watch creation fails
- Fix panic in git_panel render_status_entry (#323) by @SED4906
- Use eslint language server if installed as vscode-eslint-language-server
- Fix LSP menu anchor when status bar is at top
- Reduce git CPU usage on large repos (zed#56406)
- Downgrade notify to 9.0.0-rc.3 to fix broken FSEvent watches (Mac OS)

### Changed

- Make clicking SHA in git graph commit pane open commit diff view
- Try to improve UI font sizing and spacing (#321)
- Make diagnostics indicator toggle diagnostics editor

[roto]: https://roto.docs.nlnetlabs.nl/en/stable/

## [2.1.2] - 2026-05-23

- AltGr: Don't modify Modifiers to avoid breaking Linux (#307)

## [2.1.1] - 2026-05-21

### Fixed

- Fix git status message aligned incorrectly (#306)
- Fix .tar.gz unpack for extensions (#295)
- Debounce search by 100ms (#106)
- Workaround for flickering in wayland/wlroots (#310) by @nicoco
- Ignore eslint/status notification
- Only use option_as_alt setting on Mac OS (#307)

## [2.1.0] - 2026-05-18

### Added

- Add Supertab fallback mode setting (tab or indent) (#286)
- Add Sumi-Light theme via [Calvin Jackson, Nishant Dahiya][sumi-light]
- Add everforest light theme (#301) by @nirogu
- Add setting to treat right option as alt on Mac OS (#206)
- Improve outlines for Go (#299) by @danvolchek
- CI test and build for Windows, thanks to Zoey Rust

### Fixed

- Skip link to openssh.org when finding pull request link in git push output (#287)
- Fix AltGr / Right option detection on Mac OS (#206)
- Use window_decorations setting for settings UI and about (#297)
- Fix incorrect column display when indenting with tabs (#289)
- Support /path/to/file.txt(ln, col) style paths in terminal (second attempt) (#75)
- Fix eslint LSP not checking if server is downloaded (#296)

### Changed

- tasks: show command before output, also show args (#304) by @danvolchek

[sumi-light]: https://github.com/LogicSatinn/sumi-light-zed

## [2.0.0] - 2026-05-11

### Breaking

- Website now at <https://gram-editor.com>
- Downloaded language servers no longer auto update (#267)
- Emmyluadoc tree-sitter grammar was removed (it was broken)
- Modified default settings to be more sensible (#184)
- Removed download support for superhtml on Linux (#194) (it was broken)
- Removed settings for features that had been removed

### Added

- Add "Tight" line spacing for project panel
- Add Arch dependency check (#189) by @theDoctor
- Add Arch package build (#177) by @theDoctor
- Add optional FS poll watcher (based on [poll])
- Add tree-sitter grammar for git rebase
- RPM repository now available
- Add Refresh Folders command (#207) (zed#46291)
- Add SelectInsideDelimiters and SelectAroundDelimiters actions (#217) by @subeax
- Use patched protobuf-src for Windows support (#202) by @voltagex
- Added a menu item in the buffer and tab right-click menu for
  opening Markdown and SVG files in the preview tab. (zed#47821)
- Add ability to rename terminal tabs (zed#45800)
- Add Mermaid diagram support to Markdown preview (zed#49064)
- Add ScrollToTop and ScrollToBottom actions in Markdown preview (zed#50460)
- Add Kintsugi theme via [Giacomo Cavalieri][kintsugi]
- Add support for natively installed ESLint and Typescript LSPs (#229) by @brib
- Autoclose quotes in SQL (#183)
- Add ctrl-x g to toggle Git panel in Emacs keymap (#154)
- Update Arch Linux in readme; Add Alpine Linux (#249) by @msrd0
- Open file by absolute path in file finder (#212)
- Add an option to hide the unsaved indicator (#266) by @bux
- Make LSP auto-updating an opt-in setting (#267) by @bux
- Add option to move status bar to top of window
- Improve support for VSCodium task/debug import (#261)
- Smooth scrolling animation support (#140) (zed#44827)
- Show active file name in the status bar (zed#52381)
- List all buffers in tab switcher (zed#47079)
- Add ctrl/cmd-shift-o key binding to open tab switcher
- Add pane join actions for vim-like split close workflows (zed#50035)
- Make filenames clickable in git graph

[poll]: https://github.com/lilith/zed/commit/0334469a57a20586b28b86187028acd36559a9d3
[kintsugi]: https://github.com/giacomocavalieri/kintsugi-zed

### Removed

- Remove unimplemented CLI dev_server_token argument
- Remove emmyluadoc tree-sitter grammar; it can be pulled in via extension instead
- Remove avatar from git graph
- Remove download support for superhtml on Linux (#194)
- Remove Windows OpenConsole.exe binary from source code tree
- Removed unused message_editor and notification_panel settings
- Remove project name setting (#278)

### Fixed

- Don't terminate connection on ignorable LSP messages
- Ensure that buffer is up to date after undo (zed#51037)
- Fix edited multibuffers not saving on focus change when `autosave` setting is set to `on_focus_change`
- Fix environment variables failing to load when `nu` is the login shell
- Fix gitignore trying to watch the home directory
- Fix markdown block quote continuation highlighting (zed#51465)
- Fix missing icon in GNOME overview. (#198) by @topas-rec
- Fix opening closed projects randomly when Gram restarts (zed#50961)
- Fix rewrapping with an empty selection (zed#51742)
- Fix scrollbar breaking when UI font size changes (zed#45099)
- Fix unknown capture warning for TOML files
- Fix watcher cleanup for recreated directories (zed#50412)
- Handle FS rescan events (zed#51208)
- Handle symlinked settings files in watcher
- Include file size in DiskState to fix stale buffer reload (zed#48691)
- Open named in-memory databases as SQLite URIs (zed#50967)
- Fix crash with Unicode chars whose lowercase expands to multiple codepoints (zed#52989)
- Fix an ordering problem that led to invalid edits in display map sync (zed#52930)
- Fix out-of-bounds indexing when diff bases contain CRLF (zed#52605)
- Fix alt keybindings capturing altgr input (Mac) (#206)
- Minor fixes to the build scripts to allow a clean build on Chimera Linux (#205) by @jmc
- Fix dollar sign rendering in Markdown preview (zed#50440)
- Prevent stack overflows in Markdown parsing (zed#51637)
- Fix Markdown preview not re-rendering on external change (zed#50583)
- Fix table wrapping behaviour in Markdown preview (zed#50839)
- Make non-zero number fields editable in settings (#232)
- fix: .gitattributes stats, update langs case by @koru (#257)
- Fix file rename on FUSE-based filesystems (#269) by @mxw
- Fix history navigation in multibuffers (#275)
- Fix incorrect window size on X11 (#259)
- Improved Supertab completion
- Fix application menus hover behavior (#276) by @sir_nacnud
- Fix tab completion in file finder (#270)
- Don't install compilation artifacts when installing extension (#273)
- Compile extension in release mode (#273)
- Update vscode-eslint to 3.0.24 and fix ESLint 8-10 (#227) (zed#52886)
- Fix git graph text getting squashed (#272)

### Changed

- Modified default settings to be more sensible (#184)
- Update to Rust 1.95
- Update and clean up dependencies
- Enable panel icons if default and icon theme is changed (#172)
- Add Arch package build
- Upgrade cosmic-text to 0.18.2 (#199) by @esotericwitch
- Use SSH nicknames in display names (zed#53103)
- Bump tree-sitter for fix to wasm loading of grammars w/ reserved words (zed#52856)
- Update .gitattributes (#226) by @ivankopylov6603
- Make status_bar.show a non-experimental setting
- Rework vim/helix mode indicator
- Added screenshot to the README (#263) by @arisunz
- Updated README (#279) by @koru

## [1.2.1] - 2026-03-26

### Fixed

- Make sure to update Cargo.lock before tagging
- docs: Adopt the Zig project code of conduct policy on LLM use
- docs: Add toad to README
- docs: Add explanation for the name to README (#155)
- docs: Fix markdown link in README

## [1.2.0] - 2026-03-24

### Added

- Placeholder in empty pane when no file is open (#148)

### Fixed

- Use new icon format on Mac OS Tahoe (#146) by @kramo
- Fix: Use CompositeAlphaMode::Auto as fallback instead of ::Opaque (#149)
- Fix: handle wgpu surface recreation better (#149)
- Fix: Check for wasm-[component]-ld when detecting clang for WASI (#64)
- docs: Update installation instructions for Linux (#159) by @theDoctor
- docs: Fix a bunch of broken documentation links

### Changed

- Don't load defaults for Minimal base keymap (#151) by @tjk
- Increase contrast of selected item in Prompt window (#156) by @tjk
- Remove (untested) Snap support from script folder

## [1.1.0] - 2026-03-21

### Added

- Add AUR installation instructions to README (#38) by @nerdyslacker
- Add Gleam theme by Danielle Maywood
- Add Minimal base keymap for use with vim/helix keys (#144) by @tjk
- Add XML language server lemminx (#121) by @theDoctor
- Add XML treesitter support (#116) by @theDoctor
- Add appimage build option to bundle-linux (#114) by @theDoctor
- Add bash LSP (#132) by @theDoctor
- Add binary aur install instructions to README (#53) by @bananas
- Add default empty rustfmt config (#92) by @fzzr
- Add helix :reflow command to vim/helix modes
- Add new app icons by @kramo (#49) (#134)
- Add perl-Time-Piece to linux script (#1) by @LHolten
- Add remove trailing whitespace action (#81)
- Add subpixel text rendering, switch from blade to wgpu (#103) by @selfisekai
- Add zlib-ng-compat-static as dependency for Fedora build (#62) by @voidedgin
- Build and package for windows (#74) by @sparx
- Built in language support for Nix (#59)
- Built in language support for OpenTofu (#33) by @theDoctor
- Improved feedback when extension installation fails (#37)
- Options to adjust client side decoration rounding/shadow (#20)
- Support /path/to/file.txt(ln, col) style paths in terminal (#75)

### Fixed

- Bind vim/helix keys even if base keymap is None (#117)
- Cleanup remaining screen-capture code (#80) by @selfisekai
- Don't install WASI SDK if compatible clang is found (#41)
- Don't panic on failing to send an error notification (#136) by @selfisekai
- Enable the uninstall extension button (#32)
- Extend icon theme docs with enable settings (#6) by @Petrosz007
- Fetch newest release automatically (#83) by @scadu
- Fix LSP github download logic for pre-release (#67) by @Petrosz007
- Fix Supertab not performing word completion
- Fix `block_comment` and `documentation_comment` for Rust (#24) by @fzzr
- Fix download of tofu-ls for opentofu lsp support (#122)
- Fix empty project panel "or" divider (#109)
- Fix extensions being installed to tmp dir (#26)
- Fix menubar keyboard navigation (#119) by @aylamz
- Fix superhtml LSP (#56) by @Petrosz007
- Fix the lua-language-server asset name when downloading from github (#78)
- Fixed package name for cmake for Gentoo packages (#28) by @stepanov
- Fixes compilation issue on aarch64-linux (#61) by @voidedgin
- Make UI and Buffer Font match. (#69) by @voidedgin
- Modify single instance port numbers to not clash with Zed (#10)
- Remove more old sign-in code (#123) by @tjk
- Remove unused credentials code (#110)
- Set correct target for extension grammar (#84) by @selfisekai
- Use system clang, if it supports the wasm target (#64) by @selfisekai
- docs: Documentation around installing extensions. (#23) by @edwardloveall
- docs: Fix a few documentation links (#125) by @tjk
- docs: Fixed typos in README (#19) by @GulfSugar
- docs: Highlight that Rust in required to install some extensions (#34) by @ash-sykes
- docs: Remove mention of old feedback window (#126) by @tjk
- docs: Wasm is not an acronym

### Changed

- Move GLSL extension into [separate
  repo](https://codeberg.org/GramEditor/glsl-extension)
- Move Protobuf extension into [separate
  repo](https://codeberg.org/GramEditor/proto-extension)
- Allow for CARGO_TARGET_DIR in install.sh (#118) by @tjk
- Bump crash-handler to 0.7 (#39) by @selfisekai
- Update wild to 0.8.0 (#63) by @voidedgin
- (see [codeberg.org/GramEditor/gram](https://codeberg.org/GramEditor/gram) for
  complete list of changes)

## [1.0.0] - 2026-03-01

### Added

- First release
- Website: <https://gram.liten.app>

<!-- prettier-ignore-end -->
