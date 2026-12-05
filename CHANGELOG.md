# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.1] - 2026-09-27
### Added
- .gitattributes file is now also created from a template on project init
- `--no-update-check` global flag to turn off the default behaviour of checking if a new version of Uinit is available after every command 


## [2.0.0] - 2026-09-24
### Added
- Embedded Modules/Utils that are not downloaded when added, they are embedded into the binary so that you don't require an internet connection to use them
- You can now specify where to add a module using the `--path` argument. By default they are added to the `/Scripts` folder
### Changed
- There are no longer different types of imports (util/module/tool) everything is treated as a module instead
### Removed
- Custom aliases are removed, instead you can now import a folder or file from git directly from its url
- You can no longer manage custom bundles by editing your uinit.toml. Instead Bundles are predefined and included in this tool's binary. If you wish for a bundle to be added,
you can raise an issue.
### Fixed
- Importing and downloaded external modules would always pull the folder on the `master/main` branch even if you were trying to pull from a specific branch, this has now been fixed


## [1.0.3] - 2026-09-22
### Changed
- Flattened `setup` command. You no longer have to type `uinit setup ci ...`, you can just type `uinit ci ...`
### Fixed
- Steam command was not adhering to dry run mode
- Import command was not adhering to dry run mode 


## [1.0.2] - 2026-09-20
### Added
- Optional `--dry-run` global flag that can be used with any command to preview FileSystem changes before they actually occur


## [1.0.1] - 2026-09-20
### Added
- Added global Uinit config to set default company name and email once. Subsequent `init` commands will use the global default. Run `uinit config` to view defaults


## [1.0.0] - 2026-04-06
### Changed
- Changed 'add' to import to be more explicit about what its doing


## [0.2.1] - 2026-03-28
### Added
- You can now create a editor-test.yaml Github workflow using `uinit setup ci github editor-test`
- Prompts can now be skipped and always respond 'yes'. To do so, use the `--no-prompts` global flag with any command
- `uinit doctor` now also validates dependencies defined in your project templates and can auto fix any missing dependencies
### Changed
- Prompts are now handled by the reporter, meaning all prompts use the same design and interaction for better UX

## [0.2.0] - 2026-03-26
### Added
- Custom import paths for remote or imported assets
### Changed
- Alias commands are now changed to Remote, because there are now aliases for dependency bundles as well
- Changed how the commands are structured to make more sense and be easier to type
### Fixed
- Alias adding, removing didn't use the same standard verbose or success messages

## [0.1.1] - 2026-03-22
### Changed
- General code and symantics cleanup. No functional changes.

## [0.1.0] - 2026-03-22
### Added
- Added verbose mode for commands `uinit <command> -v`
### Fixed
- File writing wasn't atomic, now fixed

## [0.0.3] - 2026-03-21
### Added
- Doctor command `uinit doctor` to scan for setup or template inconsistencies and autofix them
- Docs to the README for how to use aliases
- Ability to add or remove custom aliases via `uninit alias add` to your local uinit.toml to override default aliases
### Changed
- Cleaned up a bunch of log messages and user feedback

## [0.0.2] - 2026-03-19
### Added
- You can now import remote assets via an alias configured in your uinit.toml. Default aliases are baked into the tool

## [0.0.1] - 2026-03-15
### Added
- Initial commit
- package-template is now a jinja2 file instead of a json