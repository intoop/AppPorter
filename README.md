<div align="center">
<img src="assets/appporter.svg" width="128" height="128" alt="AppPorter">
<h1>AppPorter</h1>
<p>Manage software declaratively on Windows</p>

[![License](https://img.shields.io/github/license/intoop/AppPorter)](/LICENSE)

![Repo Size](https://img.shields.io/github/repo-size/intoop/AppPorter)
[![Github Release](https://img.shields.io/github/v/release/intoop/AppPorter?filter=*)](https://github.com/intoop/AppPorter/releases)
![GitHub Downloads](https://img.shields.io/github/downloads/intoop/AppPorter/total)

</div>

> [!IMPORTANT]
> Pre-alpha. Use at your own risk.

## Overview

AppPorter is a plugin-based tool that declaratively manages software that traditional package managers can't handle well.

The project is written in Rust. The app is built with GPUI.

- `Source` plugins handle downloading and updating.
- `Porter` plugins manage the system by returning `Vec<Resource>`.
- AppPorter can detect the current state of each `Resource` and change it to the desired state.
- Users can clearly see the list of resources.
- Every operation is atomic and can recover after a power loss.

## Roadmap

Version 1.0 will only ship with one built-in Porter `Portable App`. It will move to a WASM-based plugin system once there are enough plugin examples.

## Download

[GitHub Releases](https://github.com/intoop/AppPorter/releases)

## License

AppPorter is licensed under the [Mozilla Public License 2.0 (MPL-2.0)](https://www.mozilla.org/en-US/MPL/2.0/).
