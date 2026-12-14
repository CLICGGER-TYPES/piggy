# Update discovery and history UI

The panel checks GitHub's stable releases list asynchronously at startup and
refreshes it every six hours. Opening Settings → Version updates and pressing
“重新检查” immediately refreshes the release list as well as checking the
existing signed update manifest. A signed manifest remains the only path that
installs an update into the current application. Release discovery only shows
version notes and official links; a release without `latest.json` is still
reported and offers its official packages for manual download.

Unread notices are stored by version in `updates/discovery-read-version.json`.
Opening the update page or using the home notice marks the discovered version
read. A later version receives a fresh notice. Discovery network failures stay
non-blocking and do not interrupt startup; the update page reports that the
network is unavailable while keeping the offline version list and official
release link available.

The offline list contains the published `v0.1.0` and `v0.1.2` releases. The
currently running version is displayed separately when it has no release-list
entry; this avoids inventing a release tag or suggesting a downgrade. The
history list does not invent `v0.1.1`. The two historical packages have direct
Linux and Windows release links. Package buttons match the exact complete
Linux tar.gz or Windows zip filename. Only versions registered in
`update_helpers::history` can be launched as a historical experience. The
history engine independently verifies the official package size and SHA-256,
copies the save into an isolated version directory, and runs the historical
binary there. The user confirms twice before launch. Unsupported releases only
expose their official release page and assets.

The default fallback link is the fixed Quark share at
`https://pan.quark.cn/s/2c97245679ad`; an existing configured custom link takes
precedence. Release-specific signed manifest links remain usable when the
default is in effect.

The targeted checks are `cargo check -p piggy-gpui --bin piggy -j1`,
`cargo test -p piggy-gpui --bin piggy update_helpers -j1`, and
`cargo test -p piggy-gpui --bin piggy update_badge_is_new_release_scoped_and_stops_after_reading -j1`.
Real rendered mouse interaction was not run here because this task forbids
local desktop/browser/VM testing; the home notice, settings badge, scrolling,
and click feedback still need independent remote UI QA.
