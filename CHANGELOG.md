## [1.5.1] - 2026-12-28

### Added

- **ui**: UI scale preferences
- **ui**: add dropdown menu component items and triggers
- add application theme
- **theme**: implement colour application logic

### Fixed

- **csp**: update devCsp to reflect new dev server port
- mute toggle layout shift

### Changed

- changelog release script
- **appearance**: simplify colour handling logic
- **status**: update status colors to use new utility classes
- **tauri**: update dev server port from 5173 to 5358

## [1.5.0] - 2026-12-26

### Fixed

- **next**: update next
- **node**: node security update
- **knis**: update knis version

### Changed

- **tray**: replace chunks_exact with as_chunks for clarity

## [1.4.0] - 2026-12-13

### Added

- add Microsoft Store MSIX packaging
- **desktop**: add startup task for Ntfy App
- **autostart**: enhance Windows autostart management and sync

### Fixed

- **deps**: update next

### Changed

- **tray**: simplify package management check in tray menu

## [1.3.0] - 2026-11-30

### Breaking Changes

- change application identifier from `com.rubixstudios.ntfy` to `au.com.rubixstudios.ntfy`

### Added

- **flatpak**: add desktop entry and metainfo for Ntfy App

### Fixed

- **aur**: correct build directory permissions
- rendering on single topic

## [1.2.5] - 2026-11-29

### Added

- **flatpak**: add Flatpak source build workflow and packaging files
- **linux**: create AUR package generation workflow
- **flatpak**: add .gitignore for generated files
- **flatpak**: add desktop entry and metainfo for Ntfy App
- **flatpak**: create Flathub configuration file
- **flatpak**: add manifest template for Flatpak build
- **flatpak**: implement source preparation script for Flatpak
- **linux**: add script to generate AUR recipe from Debian package
- **flatpak**: add Flatpak support
- **flatpak**: add Flatpak submodule and update packaging logic

### Fixed

- **ntfy**: improve attachment size check and simplify notification click logic
- **flatpak**: remove obsolete submodule registration
- **flatpak**: correct ayatana library paths
- **fonts**: bundle inter for offline builds
- **css**: restrict tailwind source detection
- **flatpak**: pin build toolchain to rust 1.100.0
- **linux**: resolve ashpd runtime feature conflict

## [1.2.4] - 2026-11-28

### Added

- **ntfy**: update libloading and proc-macro-crate
- **ui**: add tooltip component

## [1.2.3] - 2026-11-23

### Added

- **automation**: add regex and priority match types to rules
- **ntfy**: support attachments in publish input
- **deps**: update pnpm to latest version
- **deps**: add regex crate to Cargo.toml
- **automation**: priority matching and regex matching
- **ui**: implement attachment upload component
- **ui**: add test dialog for automation rules

### Fixed

- **app**: make window visible by default
- **tray**: tray icon fallback

### Changed

- **attachment**: add transition effects to remove button

## [1.2.2] - 2026-11-22

### Fixed

- enable hardware acc and fix x11 bootup, force start minimised

## [1.2.1] - 2026-11-22

### Fixed

- **ui**: adjust back button and automation add button
- **ui**: log scrollarea height
- **ui**: main inbox padding
- WAL and encryption full write overhead

### Changed

- **hotkeys**: simplify hotkey action names and descriptions
- **hotkeys**: update type references from HotkeySettings to Settings

## [1.2.0] - 2026-11-22

### Added

- **card**: conditionally hide tags based on showTags prop
- **automation**: add topic display in automation rules
- hotkey tauri window
- **hotkeys**: implement hotkey management and settings
- **context-menu**: add context menu component with various items
- server and topic sort order refractor: client, card and sidebar

### Fixed

- **markdown**: add title attribute to fallback span for links
- hotkey moved to settings system tray.
- adjust sidebar styling
- reduce saving flicker
- remove loading flicker, revert inbox label

### Changed

- **card**: adjust tag label font size and weight
- **card**: simplify tag label rendering

## [1.1.2] - 2026-11-21

### Added

- **publish-form**: add markdown option for message formatting
- **card**: add expandable content
- **card**: add dialog for enlarging image and video attachments
- **preferences**: add showTags preference for emoji display
- **tags**: tag emojis added to message topics

### Fixed

- publish form message input fix: markdown content type
- **tray**: run exit_app in a separate thread

## [1.1.1] - 2026-11-21

### Fixed

- **build**: asset release pattern
- **tray**: update menu item action from config to schedule
- **ntfy**: improve automation and stream reliability

## [1.1.0] - 2026-11-11

### Fixed

- **sec**: node security update

## [1.0.1] - 2026-11-04

### Added

- add topic icons and display name adjustments
- add sidebar toggle
- add topic icons to sidebar - adjust online indicators

### Fixed

- imports from structure adjustments

### Changed

- **ntfy**: improve sidebar structure and styling
- **ntfy**: simplify TopicIcon component props

## [1.0.0] - 2026-11-03

### Added

- removal of webshell
- **ntfy**: add topic button to sidebar and client
- **webhook**: implement server selection for webhook instance
- **build**: add support for MSVC linker argument

### Fixed

- **ntfy**: adjust gap spacing in sidebar layout
- **ntfy**: conditionally render topic button in sidebar
- **logs**: change date format size in logs component
- **automation**: add button types and improve error handling
- **ntfy**: adjust padding and spacing in message card
- **ntfy**: enhance unread message indicator in message card
- **ntfy**: update button text in message card
- **ntfy**: update message snapshot handling in useNtfy hook

### Changed

- **lib**: format code and remove unused overrides
- **ntfy**: simplify notification processing call
- **lib**: simplify window event handling
- **lib**: streamline application run process
- **startInstance**: remove unused startInstance function

## [0.4.0] - 2026-10-22

### Fixed

- **sec**: update security dep - add biome

## [0.3.4] - 2026-10-11

Maintenance release.

## [0.3.3] - 2026-10-01

Maintenance release.

## [0.3.2] - 2026-09-15

Maintenance release.

## [0.3.1] - 2026-08-30

### Added

- enhance capabilities and refactor command imports

### Fixed

- improve changelog formatting in release script
- **security**: nextjs update patch

### Changed

- clean up unused imports across multiple modules

## [0.3.0] - 2026-08-01

### Fixed

- destroy webview and attach websocket listener

### Changed

- rename webview unload functions for consistency

## [0.2.13] - 2026-07-27

Maintenance release.

## [0.2.12] - 2026-07-21

- Nextjs security dependency update

## [0.2.11] - 2026-07-21

### Fixed

- adjust Windows subsystem configuration in main.rs
- replace auto launch with autostart crate

## [0.2.10] - 2026-07-14

### Fixed

- update class names for consistency in Select component

## [0.2.9] - 2026-07-04

### Fixed

- correct reference to app in tray label synchronization

### Changed

- enhance tray functionality and update postcss dependency
- remove unused version field from NtfyTray struct

## [0.2.8] - 2026-06-29

### Changed

- issues with submenu knis

## [0.2.7] - 2026-06-29

### Fixed

- update tray identifiers for consistency
- reorganize tray module imports for clarity
- specify type parameters for tray menu items
- update startup menu item display in tray

## [0.2.6] - 2026-06-29

### Fixed

- skip

## [0.2.5] - 2026-06-27

### Fixed

- save all window states.
- ntfy can now be opened from the system tray using the default click action.
- tray control menus have been moved to secondary click actions.
- the default window size has been increased.
- window size and position are now remembered between sessions.
- adjusted to support taskbar visibility.
- window state is saved before the window is hidden to the tray.

## [0.2.4] - 2026-06-24

### Fixed

- instance url consistency with webhook ui

## [0.2.3] - 2026-06-18

Maintenance release.

## [0.2.2] - 2026-06-07

### Fixed

- **ui**: schedule text and update readme.md

## [0.2.1] - 2026-06-01

### Fixed

- **listeners**: additional checks to ensure attached listeners are isolated to ntfy

## [0.2.0] - 2026-06-01

### Added

- add configuration window and related components

### Fixed

- update Ubuntu version in build workflow to 24.04
- update Ubuntu dependencies in build workflows for improved compatibility
- **schedule**: default consistency with backend tauri
- **schedule**: expose time_to_minute to listeners

## [0.1.3] - 2026-05-31

### Added

- add import/export functionality for automation rules in modal component
- enhance automation rule matching with new message processing and add multiple application templates

### Fixed

- correct typo in matchValue for Netflix automation rule
- add missing libpipewire dependency for Ubuntu build

## [0.1.2] - 2026-05-30

### Added

- implement sound module with volume control and cleanup logs functionality
- refactor execution logging and add token replacement functionality
- implement cross-platform volume control functionality with Linux and macOS support
- add system module with power control functionalities including hibernate, logout, reboot, shutdown, and sleep
- add screen module for taking screenshots

### Fixed

- remove unnecessary cleanup_logs call in test_run function
- remove unnecessary whitespace in baseSchema definition

## [0.1.1] - 2026-05-29

### Fixed

- enhance automation rule handling and logging, improve argument parsing

## [0.1.0] - 2026-05-29

### Added

- add automation feature with UI and backend integration
- implement automation rule management with CRUD operations
- enhance automation UI with improved layout and scrollbar styling
- add hidden span for accessibility in automation UI
- implement logs management with UI and backend integration
- enhance automation module with new action types and configuration options
- restructure automation module and update schemas
- implement notification handling and improve payload structure
- update automation components with alert dialog and refactor test rule handling
- **automation**: in development automation rules.

### Fixed

- update tray menu item labels for clarity and consistency
- handle undefined rule properties in modal inputs
- update search placeholder and button label for clarity in automation UI
- adjust button class order for consistent styling in automation and logs components
- unify scrollbar styling for consistent appearance across components
- ensure safe string conversion for search filter in automation rules
- update dependencies in Cargo.lock and improve validation logic in automation modules
- update message display for empty search results in automation rules
- update log loading logic to use a ref for current page and improve scrollbar styles
- improve scrollbar styles for better visibility and consistency

### Changed

- extract webhook URL builder utility
- move readUrl and saveUrl utilities to lib/tauri for better organization
- rename volume module IDs for clarity and update related logic
- remove 'runScript' action type and related logic from automation components
- remove custom EventSource handling and improve WebSocket message validation

## [0.0.15] - 2026-05-26

### Added

- enhance webhook page layout and improve input handling

### Fixed

- update tray menu items for consistency and clarity

## [0.0.14] - 2026-05-25

### Fixed

- update asset name pattern key in build workflow
- rename clear_instance_url to clear_instance for consistency
- update ntfy app instance screenshot
- update window label check in setup_window_events function

## [0.0.13] - 2026-05-25

### Fixed

- correct capitalization of "ntfy" in tray menu item
- add asset name patterns for macOS, Linux, and Windows builds
- update pnpm package manager version to 11.3.0

## [0.0.12] - 2026-05-24

### Fixed

- update menu item ID from "show" to "open" for consistency

## [0.0.11] - 2026-05-23

### Fixed

- ensure webhook window is unminimized before showing

## [0.0.10] - 2026-05-23

### Added

- add webhook functionality with UI components and window management

### Fixed

- update windows screenshot
- adjust formatting and import statements in Webhook and Textarea components

## [0.0.9] - 2026-05-22

### Fixed

- update publisher name in tauri configuration
- update version reference in security policy and remove best practices section

## [0.0.8] - 2026-05-20

### Changed

- Event listeners are no longer tied to intercepted console log output.
- Notification handling now hooks directly into native browser WebSocket and EventSource APIs for improved reliability and compatibility.
- Removed domain restrictions that previously limited listeners to websites containing ntfy in the hostname.
- Notification interception now works across all supported webviews and services.
- Improved runtime stability by removing console monkey patching logic.
- Reduced dependency on frontend implementation details from third-party services.

## [0.0.7] - 2026-05-20

Maintenance release.

## [0.0.7] - 2026-05-20

Maintenance release.

## [0.0.6] - 2026-05-17

### Added

- open external url to default browser.
- add tauri-plugin-opener for external URL handling

### Fixed

- update notification text and hide documentation link
- trim whitespace from instance URL input
- update package dependencies and tauri configuration
- update winnow dependency to version 1.0.3

### Changed

- reorganize URL configuration commands into settings module
- remove unused dark theme variables and clean up CSS

## [0.0.5] - 2026-05-13

### Fixed

- update autostart menu item label to "Auto Start"
- reorder dependencies in Cargo.toml for clarity
- remove duplicate description in Cargo.toml
- update default app URL in tray setup for proper navigation
- update style ID in page load handler and simplify browsing data cleanup
- add tauri-plugin-process dependency

## [0.0.4] - 2026-05-13

### Added

- add updater plugin and implement update check in tray menu

### Fixed

- update changelog link in release body to point to the main branch
- update autostart menu item label to "Boot On Startup"

## [0.0.3] - 2026-05-12

### Fixed

- update security policy and correct contact information
- update app identifier and add publisher information
- version to 0.0.2 in package.json, Cargo.toml, and tauri.conf.json

## [0.0.3] - 2026-05-12

### Fixed

- update security policy and correct contact information

## [0.0.2] - 2026-05-12

### Fixed

- **windows**: remove terminal window from app launch
