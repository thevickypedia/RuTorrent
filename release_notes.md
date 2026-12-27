Release Notes
=============

v2.0.0 (12/27/2026)
-------------------
- [96e07d3](https://github.com/thevickypedia/RuTorrent/commit/96e07d3755dad180e20dcb00f419eeeab1997d52) chore: Release ``v2.0.0``
- [9d3c037](https://github.com/thevickypedia/RuTorrent/commit/9d3c037f0b0203aea826c108f656ba303169484a) docs: Update docstrings and README.md
- [64471e3](https://github.com/thevickypedia/RuTorrent/commit/64471e31aafed5c4643b4aca4a563cfd0bc602c0) feat: Handle authentication based on cookies instead of session storage
- [994f7bc](https://github.com/thevickypedia/RuTorrent/commit/994f7bca87129b2a95c062f088d1bfcf1eb1907c) style: Change toast identifier from ``success`` to ``info``
- [13825b1](https://github.com/thevickypedia/RuTorrent/commit/13825b1079a438cbeef111d85304b5aee29dfd93) feat: Create a new endpoint to ``/deauthenticate`` with logout function in the UI
- [033a2eb](https://github.com/thevickypedia/RuTorrent/commit/033a2eb7e8e7927e006501b8a401e7b1c43f0c47) feat: Clear ``session_manager`` table during startup and shutdown
- [6b834ae](https://github.com/thevickypedia/RuTorrent/commit/6b834aee378a61a909605667bf8f8e9228c991f7) feat: Refactor UI authentication to align with industry best practices
- [f656288](https://github.com/thevickypedia/RuTorrent/commit/f6562887be8493c61735ea6789fe4bf142630f5e) chore: Update .gitignore
- [ff26205](https://github.com/thevickypedia/RuTorrent/commit/ff26205525b687a175b43bae7fe3ee8ad40fa3eb) refactor: Remove docker build in startup.sh
- [231f4ed](https://github.com/thevickypedia/RuTorrent/commit/231f4edd26ae7e631c9f7ecdb3707b4a0537a928) chore: Update release notes for v1.3.0

v1.3.0 (12/26/2026)
-------------------
- [d80797f](https://github.com/thevickypedia/RuTorrent/commit/d80797f4499c8fb9a00a0e0c2b227b545b32d434) chore: Release ``v1.3.0``
- [b68c59d](https://github.com/thevickypedia/RuTorrent/commit/b68c59d5d604caea8ec0decf62123a1a03389be7) style: Show a tooltip in the info modal when rsync is not configured
- [25c5bbb](https://github.com/thevickypedia/RuTorrent/commit/25c5bbb88941a3f1829500501c9a6f497acfb97b) style: Show a tooltip when edit button on info modal is disabled
- [2378351](https://github.com/thevickypedia/RuTorrent/commit/2378351bebc170619310ef48aa5a8442c6f7df14) style: Set default sort option to ``added`` in descending order
- [784d16b](https://github.com/thevickypedia/RuTorrent/commit/784d16b691f66c87d0b5cc0c800210e81fd50464) feat: Allow update options for downloading torrents from the UI layer
- [6ad0365](https://github.com/thevickypedia/RuTorrent/commit/6ad03654310192b3072144608b332acfa90238aa) refactor: Change ``RetryTorrentRequest`` to ``UpdateTorrentRequest``
- [ea4b958](https://github.com/thevickypedia/RuTorrent/commit/ea4b95896af728edd9c21eafeeb9d1df4cb7a26b) feat: Update the API to support retry request to update an in-progress item in the database
- [1d80912](https://github.com/thevickypedia/RuTorrent/commit/1d8091225a792696902a764fc2a054e048e62534) feat: Update docker compose and helper scripts
- [b8646f6](https://github.com/thevickypedia/RuTorrent/commit/b8646f64f13841f882c549c42c82fb8ce52d1c1a) perf: Loop through qbit login errors with a max threshold instead of panicking on the first failure during startup
- [a1472b9](https://github.com/thevickypedia/RuTorrent/commit/a1472b932833827e8043a03059947d005139201b) refactor: Alter the output format for helper function that prints the db contents
- [df99d3b](https://github.com/thevickypedia/RuTorrent/commit/df99d3be36bb62081497e2ab7ede82fce633c0ae) style: Print database helper in a table format
- [4254427](https://github.com/thevickypedia/RuTorrent/commit/4254427f06ec8f7a0358693593a461e2b7071ba5) refactor: Move startup warnings to lib.rs
- [5ba0539](https://github.com/thevickypedia/RuTorrent/commit/5ba0539348dc8313f7536b7f2c2390da4fbb9ba9) feat: Include a new config var for database filepath
- [6618b1b](https://github.com/thevickypedia/RuTorrent/commit/6618b1b66ccf2999a012c77e9de0769b8781c2b6) revert: Rollback support for *arr stack
- [fd19a55](https://github.com/thevickypedia/RuTorrent/commit/fd19a5547eca15025f20f19496fc7216c3cca6d8) feat: Integrate a qBit API proxy interface to support the *arr stack
- [5651cfd](https://github.com/thevickypedia/RuTorrent/commit/5651cfd7765265c6f2d97e3095810145b3b93e16) feat: Bind mullvad binary for VPN features and support hints in docker context
- [522d66a](https://github.com/thevickypedia/RuTorrent/commit/522d66ad21f6a08d3f72b04e9e546e911af3f5bb) feat: Create an option to log in/out of mullvad during application startup/shutdown
- [eb9073f](https://github.com/thevickypedia/RuTorrent/commit/eb9073f1babb55a328382d6fbff170ee1d382f36) feat: Expose application's ``SAVE_PATH`` for docker context and update tor image
- [5cb1b11](https://github.com/thevickypedia/RuTorrent/commit/5cb1b1175927d9519869d7ea5b7e28ff1bb30e29) fix: Fix silent failures on ntfy notifications
- [4fe2515](https://github.com/thevickypedia/RuTorrent/commit/4fe25154faeef48fdfd3e61ff71300b666a2433e) feat: Add ``/downloads`` location in ``startup.sh`` for docker context
- [a17ac57](https://github.com/thevickypedia/RuTorrent/commit/a17ac5755af44b22158e286e8e30230f6cbc0ca1) fix: Avoid failing on success match for qBit login response
- [43adb77](https://github.com/thevickypedia/RuTorrent/commit/43adb772656278acd6bab69d38f0f2c55065bcb9) fix: Avoid remote qBit warning banner for docker runs
- [c53746d](https://github.com/thevickypedia/RuTorrent/commit/c53746d90efbc0dd3ad724d35d5ab07bd1e6ff8d) perf: Mount a cache volume for docker to speed up local builds
- [b281f84](https://github.com/thevickypedia/RuTorrent/commit/b281f84d4a4abb9b4dfa16820b2f5548a5a6e97e) ci: Add a new workflow to release docker image to docker hub
- [555aeb9](https://github.com/thevickypedia/RuTorrent/commit/555aeb9dec1a1edbb4c74832763774140d0be495) feat: Handle all docker containers from a single orchestration file
- [87c686a](https://github.com/thevickypedia/RuTorrent/commit/87c686a4f2f8dfb85bebba42d0670eb2abc579a3) chore: Add startup script and docker-compose for qBit
- [fd79800](https://github.com/thevickypedia/RuTorrent/commit/fd79800bdcb89a7d9a1a74d8c15658aa8371f35b) chore: Bump dependencies
- [e87dde6](https://github.com/thevickypedia/RuTorrent/commit/e87dde602e0a75dfd937ff9749611a77c1b83db3) refactor: Update styling for components in openapi
- [0274b32](https://github.com/thevickypedia/RuTorrent/commit/0274b3299af187717ed7c03c673d28d3c3d7db4a) chore: Update release notes for v1.2.0

v1.2.0 (11/22/2026)
-------------------
- [e369522](https://github.com/thevickypedia/RuTorrent/commit/e369522655b52ddbd21634e65c11ec346d21d789) chore: Release ``v1.2.0``
- [c2138cc](https://github.com/thevickypedia/RuTorrent/commit/c2138cccc2c773f680239fb10a63c8ddb53737c9) chore: Bump dependencies
- [a45c055](https://github.com/thevickypedia/RuTorrent/commit/a45c055badae0c7f94fb58439325e8dd5b9aa9f5) docs: Update README.md
- [4590fe1](https://github.com/thevickypedia/RuTorrent/commit/4590fe1ebbd658b31a7a6496f30b03bbb41bc85f) perf: Change all file IO operations on ``hints`` to be asynchronous
- [d81ffd6](https://github.com/thevickypedia/RuTorrent/commit/d81ffd6dd13318293ac706c93483cedfcb9c2098) feat: Add new ``PATCH /hints`` endpoint and improve code re-usability
- [41a49e6](https://github.com/thevickypedia/RuTorrent/commit/41a49e6d58c4261ebab51515ce4717883662554b) feat: Add new ``PUT /hints`` and ``DELETE /hints`` endpoints
- [8716588](https://github.com/thevickypedia/RuTorrent/commit/87165883cdd6522391451fdd87db90ba8c404889) perf: Replace hardcoded ``hints.json`` with env config
- [0793ce5](https://github.com/thevickypedia/RuTorrent/commit/0793ce592b2893c99c3dca82ce61cf290236fbe8) feat: Update UI to support the new ``GET /hints`` endpoint
- [e7acc78](https://github.com/thevickypedia/RuTorrent/commit/e7acc784691075b4a7cdd865498c3e4031a87844) feat: Make ``GET /hints`` respond with a structured dataset
- [c880094](https://github.com/thevickypedia/RuTorrent/commit/c8800942d52ccd824e49c237045d0c33d9295ba9) feat: Include a ``GET /hints`` endpoint to support the UI for ``remote_path``
- [95550eb](https://github.com/thevickypedia/RuTorrent/commit/95550eb0a0ff9a8c64878f17d40ff793b9285ae8) chore: Update release notes for v1.1.1

v1.1.1 (11/07/2026)
-------------------
- [fcd2c85](https://github.com/thevickypedia/RuTorrent/commit/fcd2c85b081a979bb6c578cb43d699f937f9a126) chore: Release ``v1.1.1``
- [82be5eb](https://github.com/thevickypedia/RuTorrent/commit/82be5eb60596e24d41438c92738aebaaca0dece7) refactor: Remove redundancies in the UI template
- [dce4131](https://github.com/thevickypedia/RuTorrent/commit/dce4131529457045b94c16392980ae9c20fd1805) refactor: Move ``qbit_get`` func to ``qbit`` module
- [11b85cf](https://github.com/thevickypedia/RuTorrent/commit/11b85cf86aa026bf06966311866d6b166a9ca8a4) docs: Update README.md
- [cc87257](https://github.com/thevickypedia/RuTorrent/commit/cc872575442d32bc5825582b0f811c72249f0c3d) feat: Notify the user in case of an unrecoverable error in the background task
- [910e2f9](https://github.com/thevickypedia/RuTorrent/commit/910e2f900a795867ffbf356c880f2c9c45556668) perf: Reset ``max_auth_errors`` after successful qBit client creation in background tasks
- [b1b91f0](https://github.com/thevickypedia/RuTorrent/commit/b1b91f091ce90b234f90950bf9148b6ce576ed76) chore: Update release notes for v1.1.0

v1.1.0 (10/28/2026)
-------------------
- [62ea761](https://github.com/thevickypedia/RuTorrent/commit/62ea7610e6f7feb9316fe3a2ee081fb4919da505) chore: Release ``v1.1.0``
- [9bb2aec](https://github.com/thevickypedia/RuTorrent/commit/9bb2aecd3094c64f3ac2b4cd616bb0b6851c42cf) feat: Await ``connected`` state when features are toggled; Show a spinner for the UI until connected
- [72ff707](https://github.com/thevickypedia/RuTorrent/commit/72ff707870c99f71432da5a0eecfabc041e35289) refactor: Remove func level imports
- [b7b5deb](https://github.com/thevickypedia/RuTorrent/commit/b7b5deb3bd9ced10c74f2b90bb81c428eb42eca5) refactor: Categorically modularize the entire project
- [f7ed660](https://github.com/thevickypedia/RuTorrent/commit/f7ed660f8b995decea6329ee7dc7b6561bed52ef) feat: Support mixed response object in the SwaggerUI for ``GET /vpn`` and ``GET /categories`` endpoints
- [3260599](https://github.com/thevickypedia/RuTorrent/commit/3260599792e8f0b84b44a3a6e93302e0456ebf8a) style: Add emojipedia icons for VPN alerts/warnings in the UI
- [8232d74](https://github.com/thevickypedia/RuTorrent/commit/8232d743b7e6b6285fabf98b9a2e8eb5e0f2e54a) feat: Add an option to display and toggle vpn features from the UI
- [4efe636](https://github.com/thevickypedia/RuTorrent/commit/4efe6369021fd932047c4cb3e4b5719eda79ad6e) fix: Handle additional features in vpn status response
- [17061b1](https://github.com/thevickypedia/RuTorrent/commit/17061b10b79de7fd8438bf9df22a47c60acf35c4) feat: Update ``GET /vpn`` endpoint to ONLY return features when queried with ``?features=true``
- [4bd6694](https://github.com/thevickypedia/RuTorrent/commit/4bd6694f5f807cfcd4ac0ff8ea7f39d854f1c543) feat: Add a ``PATCH /vpn`` route to toggle features
- [84071bf](https://github.com/thevickypedia/RuTorrent/commit/84071bfdc78ce4091ec9126f4316a6bf1c127e6b) feat: Include features in ``GET /vpn`` response
- [275b832](https://github.com/thevickypedia/RuTorrent/commit/275b8324bc285e9395f2090a80726f00fbb5a4e3) chore: Update release notes for v1.0.0

v1.0.0 (10/25/2026)
-------------------
- [d3237b6](https://github.com/thevickypedia/RuTorrent/commit/d3237b6d1b2138a309973c011eb4f21b7fb16b9f) chore: Release ``v1.0.0``
- [e59ce75](https://github.com/thevickypedia/RuTorrent/commit/e59ce75204b16a23242f87324ed4497b60b78f8a) docs: Update docstrings and README.md
- [a29e8db](https://github.com/thevickypedia/RuTorrent/commit/a29e8db15737e10bb037820360f273f55cd0c62f) revert: Rollback docker support
- [973d8ef](https://github.com/thevickypedia/RuTorrent/commit/973d8ef630c7e49c9a397b153cdbe4d3d91f0d31) feat: Add docker support
- [dbf7974](https://github.com/thevickypedia/RuTorrent/commit/dbf7974edf8a33092182a8a9fa4bba08706443e6) docs: Update README.md for tor proxy
- [6f0728a](https://github.com/thevickypedia/RuTorrent/commit/6f0728a96617b1443ff17852a886649620935dc9) refactor: Remove ``strict`` parameter for ``GET /search`` endpoint
- [1d5d725](https://github.com/thevickypedia/RuTorrent/commit/1d5d725a2107054099a023eec03602772ef83295) perf: Remove all ``tor`` env to a single ``tor_url`` and add a safety net for incoming search requests
- [94d2713](https://github.com/thevickypedia/RuTorrent/commit/94d271355ab2acc6c26a3254a377b0543f5aafcf) fix: Avoid capping parallelism with ``max_workers``
- [59d7c09](https://github.com/thevickypedia/RuTorrent/commit/59d7c0906b22c654e420b8d3659ca65c503d5826) perf: Handle edge-case scenarios to avoid potential panic; update docstrings and re-format code
- [3273158](https://github.com/thevickypedia/RuTorrent/commit/3273158aa4238fe19cce1213ed66188cff16a7a5) perf: Avoid duplicates slipping through because base32 ``btih`` hashes never match qBit’s 40-character hex
- [e3f0b88](https://github.com/thevickypedia/RuTorrent/commit/e3f0b88a6f601ac215acb0f97c2d0371f47709fb) fix: Update ``shuffler`` returning the request after the first relay is rejected
- [e3b164b](https://github.com/thevickypedia/RuTorrent/commit/e3b164bca9cde5dc129d850f9dc5fc2d7b38f15b) fix: Update ``PATCH /torrent`` to raise 404 when torrent is missing in qBit
- [9c3d13b](https://github.com/thevickypedia/RuTorrent/commit/9c3d13b64c82b6e2565c09ccce7906542bd54030) perf: Remove a deadlock scenario with ``pending_lock`` in ``PUT /torrent`` endpoint
- [55829e7](https://github.com/thevickypedia/RuTorrent/commit/55829e74d42eac5b8899cc50cb6ff8ffc8bdfcd1) perf: Catch duplicates in the same request in ``PUT /torrent`` endpoint
- [6a6221a](https://github.com/thevickypedia/RuTorrent/commit/6a6221a89c64b06ce8f60bf04accd7c9ae85751c) fix: Avoid selections checking an empty-state row; differentiate ``rsyncTimeout`` and ``requestTimeout`` for explore download
- [ece4c7a](https://github.com/thevickypedia/RuTorrent/commit/ece4c7ac6f5211847f47adc6ad3e9693ba835f9e) feat: Use ``hash`` as the identifier for all API endpoints
- [055f649](https://github.com/thevickypedia/RuTorrent/commit/055f64991cc76941b48caaf9ef6372168690558e) refactor: Re-architecture API routes; replace ambiguous ``/retry`` and ``/pause`` endpoints
- [b1efc66](https://github.com/thevickypedia/RuTorrent/commit/b1efc66e8a271c2993408627871bdb7a74e32962) perf: Add fallback for icon links in the UI
- [e496491](https://github.com/thevickypedia/RuTorrent/commit/e49649175e2456461db2770d18d6edad3df7a5f4) feat: Add tags to endpoints in swagger UI
- [4c875fd](https://github.com/thevickypedia/RuTorrent/commit/4c875fdb0bb151a6b7d8e4d3de131a5c051dfd85) refactor: Add a new ``DELETE /vpn`` endpoint to disconnect instead of overloading ``POST /vpn`` endpoint
- [bcaf717](https://github.com/thevickypedia/RuTorrent/commit/bcaf717a9d0fe75e40172390d616c2e5226c45df) perf: Update schema to include ``lockdown`` mode and enable control via WebUI
- [88aa791](https://github.com/thevickypedia/RuTorrent/commit/88aa791fc46170a5fce9d5f69342a21df7bb93d5) feat: Make ``lockdown`` mode simplistic and modify-able through the UI
- [84e7063](https://github.com/thevickypedia/RuTorrent/commit/84e7063f649f6f4cde1b15616ba514387f0af009) perf: Avoid requests getting 502 even when tor client is set to ``non-strict`` mode
- [90d250a](https://github.com/thevickypedia/RuTorrent/commit/90d250acf6ca2bf0783259c78aef52d8431922a1) docs: Update docstrings and formatting
- [6c1fb80](https://github.com/thevickypedia/RuTorrent/commit/6c1fb808f853e88b84c0a97fda624887c93970db) perf: Construct the details object for ``MullvadResponse`` leniently
- [85fb8d6](https://github.com/thevickypedia/RuTorrent/commit/85fb8d6f2fa12565ef042dc21ce05ebc1333e7d4) perf: Ensure ``eligible_relays`` use case-insensitivity
- [2e7e9e8](https://github.com/thevickypedia/RuTorrent/commit/2e7e9e8936788e50eee6beceb417439cc651efec) perf: Remove ``target_connector`` and move the logic into ``shuffler`` for vpn module
- [e3d647b](https://github.com/thevickypedia/RuTorrent/commit/e3d647bceffd93169a9b49d07b1fab9552a98f17) perf: Catch conflicting whitelist/blacklist entries
- [9bc9f61](https://github.com/thevickypedia/RuTorrent/commit/9bc9f612955c487e267a644d5dacafa8825c4b0a) refactor: Set authenticator to only use the reference to request object
- [7b02cfd](https://github.com/thevickypedia/RuTorrent/commit/7b02cfdbe2b6799125c70842dad163e3ec9b8f23) perf: Automatically disable lockdown mode when disconnecting from an external host
- [25de190](https://github.com/thevickypedia/RuTorrent/commit/25de1902ed9b9960b6c06ebcf4ef3c1671032cf4) perf: Fall back to the hash when ``dn`` is missing for name field
- [57c54d7](https://github.com/thevickypedia/RuTorrent/commit/57c54d78fe05ed3f2d467c109310232ca883416f) perf: Add a per-torrent dir check before using ``remove_dir_all`` to avoid accidentally wiping other dirs
- [b9db908](https://github.com/thevickypedia/RuTorrent/commit/b9db9088b5392f6739018a2d7796650df812dd36) fix: Remove line breaks and comments from trackers loaded through fileio
- [5f16e52](https://github.com/thevickypedia/RuTorrent/commit/5f16e523e258f38aeb1e68c580feab492df22321) fix: Avoid ignoring the blacklist for fallback
- [b08e31f](https://github.com/thevickypedia/RuTorrent/commit/b08e31f500824075642a9d7adcac1f3306e31769) perf: Make ``run_command`` asynchronous for ``mullvad`` cli interactions
- [45ff5f2](https://github.com/thevickypedia/RuTorrent/commit/45ff5f2f3e52d21725c7c27da7c5db7a635788a9) docs: Update docstrings, type hints and overall formatting
- [bdb6403](https://github.com/thevickypedia/RuTorrent/commit/bdb6403ef7880938d0eec6fba651e4c0ac1d2dd9) fix: Avoid raising 500 when failing to store qBit success response in DB
- [86b4241](https://github.com/thevickypedia/RuTorrent/commit/86b42410a1a1dad20a7cd5759d11cf7e506c44a3) perf: Update all API endpoints to raise specific errors instead of generic codes

v0.9.1 (10/21/2026)
-------------------
- [8e5d19d](https://github.com/thevickypedia/RuTorrent/commit/8e5d19d0567417bf27ff2c5542d79c6c53cfb298) chore: Release ``v0.9.1``
- [4e70901](https://github.com/thevickypedia/RuTorrent/commit/4e709018d3b15c6e5a766e0ee415f5c5324e94a2) chore: Bump dependencies
- [5178e28](https://github.com/thevickypedia/RuTorrent/commit/5178e286221bc38f42a375cd33d2f5b56c7f3ae8) feat: Support custom filepath to ``relays.json`` using ``mullvad_relay_cache`` env var
- [e2a876f](https://github.com/thevickypedia/RuTorrent/commit/e2a876f0a0f8da4a6590fb39f10e453b89827270) refactor: Change ``node`` references to ``hostname``
- [a07eea1](https://github.com/thevickypedia/RuTorrent/commit/a07eea141c3dcb8adfd35e8a574c8844aacf7196) feat: Change vpn mechanism from a relay based to location based selection
- [7152692](https://github.com/thevickypedia/RuTorrent/commit/7152692512f6f3045d21445404258e4a70ae8712) chore: Update release notes for v0.9.0

v0.9.0 (10/20/2026)
-------------------
- [8f38404](https://github.com/thevickypedia/RuTorrent/commit/8f38404007b9623a1cb3fb14ecd53d2b4d177108) chore: Release ``v0.9.0``
- [4f09631](https://github.com/thevickypedia/RuTorrent/commit/4f096315f118e4a6bfabf6638f1a3164e9b2436d) fix: Avoid requiring both ``whitelist`` and ``blacklist`` for preferences to be considered
- [5c546fd](https://github.com/thevickypedia/RuTorrent/commit/5c546fdb551640790c3286e6aa614cafdf65886d) refactor: Make response for ``PUT /torrent`` follow a proper schema instead of a generic ``HashMap``
- [2af148e](https://github.com/thevickypedia/RuTorrent/commit/2af148e02e542412decbf3d8805ab3b359137429) ci: Run release notes on macOS runners; update checkout actions version
- [0526a7f](https://github.com/thevickypedia/RuTorrent/commit/0526a7f752a77d4c047f47b0ea29e3559d451a2c) chore: Update release notes for v0.8.0

v0.8.0 (10/20/2026)
-------------------
- [1ff0892](https://github.com/thevickypedia/RuTorrent/commit/1ff08929c67263fee711db8650fb3bf902d0cf8b) chore: Release ``v0.8.0``
- [21b71e2](https://github.com/thevickypedia/RuTorrent/commit/21b71e28bee0a85c60f33d773b6b3b37ecf6314d) docs: Update README.md and add TODOs for v0.9
- [b868cc9](https://github.com/thevickypedia/RuTorrent/commit/b868cc90f8e314eb91c4c9b14627f91512b6cf66) fix: Move notification block out of await mechanism for vpn reconnect
- [805b3ce](https://github.com/thevickypedia/RuTorrent/commit/805b3ceeab1d294f0f47c25522949713b49f6a5c) fix: Fix an edge case where ``reconnect`` will fail if there isn't an existing connection with mullvad vpn
- [b00f5e6](https://github.com/thevickypedia/RuTorrent/commit/b00f5e6dd613dec913990272d952e95f05183ff8) refactor: Set optional query params as optional in swagger
- [0c5c166](https://github.com/thevickypedia/RuTorrent/commit/0c5c1661764db186c6ce445bf924a6d3db7460d7) feat: Notify user after exhausting all attempts to restore VPN connection
- [f0ed7cb](https://github.com/thevickypedia/RuTorrent/commit/f0ed7cbe1e49ab9ab68d6a30a3a0e28e80930e41) refactor: Move notifier to it's mod
- [7790015](https://github.com/thevickypedia/RuTorrent/commit/779001523ccc3c4e0858fb2156a225836a3e25c8) perf: Create a simplified fallback mechanism when relays stall during connection
- [9673841](https://github.com/thevickypedia/RuTorrent/commit/96738411a14fdf3eaa71d884be83fe0650091c17) revert: Rollback complex logic to reset relays
- [bb41bf1](https://github.com/thevickypedia/RuTorrent/commit/bb41bf17263b381bf6d34ee3cd719bbd8edc1d69) perf: Create a fallback mechanism for relays stalling to connect
- [878e0ca](https://github.com/thevickypedia/RuTorrent/commit/878e0ca693b96f871f3c13c8514a0c27dd18e8ed) fix: Fix a bug in whitelisting, and skip currently connected relay when shuffling VPN relays
- [e7fafb5](https://github.com/thevickypedia/RuTorrent/commit/e7fafb5c97c8e27f75fabe5a36aa7f1603c751f5) perf: Await connection for ``disconnected`` state as well
- [8893909](https://github.com/thevickypedia/RuTorrent/commit/8893909876164659246659e2616f2ea9872fc195) style: Grayout toggle button when state is disconnected; hide the toggle button in details view
- [1a13ef9](https://github.com/thevickypedia/RuTorrent/commit/1a13ef92620a29a349c01e76a752dce9ba33b6ee) feat: Include an option to disconnect VPN
- [3eef5ad](https://github.com/thevickypedia/RuTorrent/commit/3eef5ad4a84c0b908d3f1c16686c4a7b626b78ae) feat: Include IP and location information even when vpn ``state`` is ``disconnected``
- [45d4e7d](https://github.com/thevickypedia/RuTorrent/commit/45d4e7d996af6ebd14e914ee87ca59513a161deb) style: Move link to mullvad into ``vpnFormContent``
- [5f94c1b](https://github.com/thevickypedia/RuTorrent/commit/5f94c1b2acdc99fe5faf8eb52f76d7fda0f960f2) style: Add an indicator when NOT CONNECTED
- [14bbed1](https://github.com/thevickypedia/RuTorrent/commit/14bbed1ccc6dd6620c0aa3ea83c1d212a1168dcd) feat: Get and update VPN connections through the UI
- [080236a](https://github.com/thevickypedia/RuTorrent/commit/080236ae24fff59eba2a24f51dd71b87c127283f) refactor: Remove ``GET /ip`` endpoint and related code
- [d618c87](https://github.com/thevickypedia/RuTorrent/commit/d618c87cb45d9874bca65035e6d9a8c6b3b0e3ce) perf: Avoid double loop for whitelist and blacklist
- [6f6dc0c](https://github.com/thevickypedia/RuTorrent/commit/6f6dc0c81b621cbd93a3f4fe4a74a0992ac93f50) fix: Fix condition logic making final relays empty when whitelist is provided
- [f82165d](https://github.com/thevickypedia/RuTorrent/commit/f82165db8bd2dca3449225b38d13d355c1ec7f39) feat: Create a new endpoint to get IP info
- [e6332da](https://github.com/thevickypedia/RuTorrent/commit/e6332da46618bb29e19db4438632c812968d2dbd) feat: Add a ``GET /vpn`` endpoint to get the current relay information
- [5c73627](https://github.com/thevickypedia/RuTorrent/commit/5c73627983dd9c0e2025340c6bcbbcf6dfa8c15f) feat: Add an API endpoint to connect to vpn via mullvad cli
- [f282acb](https://github.com/thevickypedia/RuTorrent/commit/f282acba93df006bde46a0863a371eb1dd31f19e) feat: Add base functionality for vpn relay toggle
- [53f74ab](https://github.com/thevickypedia/RuTorrent/commit/53f74abf6c0a393460ee4890700f89fe7ef607bc) chore: Update release notes for v0.7.3

v0.7.3 (10/18/2026)
-------------------
- [dfd639a](https://github.com/thevickypedia/RuTorrent/commit/dfd639a64fa191531c48f85b4898d73db22eafc8) chore: Release ``v0.7.3``
- [faf1ee2](https://github.com/thevickypedia/RuTorrent/commit/faf1ee2cbe4631dd501eafe506733fe6745d9526) feat: Put ``hydrate_categories`` behind a boolean flag
- [a6567fa](https://github.com/thevickypedia/RuTorrent/commit/a6567fa46ba19483891628f6a575ecfed4f92b45) perf: Update hydration for the category
- [4ee872b](https://github.com/thevickypedia/RuTorrent/commit/4ee872bf6857f135c4cdd3542df64128beb9c80e) feat: Add category name instead of Id in the response schema for search
- [9539e6d](https://github.com/thevickypedia/RuTorrent/commit/9539e6d7719e8a852335bef5847ffd6e6669c71e) style: Hide ``strict`` button when ``use_tor`` is disabled
- [93af6f2](https://github.com/thevickypedia/RuTorrent/commit/93af6f26af6285112e2ca8c080d30e05bf2fb692) feat: Keep footer consistent across main and explore pages; make drop downs for category scrollable
- [2d69940](https://github.com/thevickypedia/RuTorrent/commit/2d69940361ba29410ef56ee611b9d1bbafc4d181) feat: Add nested category drop-down option in the UI
- [9c27ebb](https://github.com/thevickypedia/RuTorrent/commit/9c27ebb743b88c4318a7587776632f9b4dcb7aac) feat: Add an endpoint to get search categories
- [4746331](https://github.com/thevickypedia/RuTorrent/commit/4746331fa1c9419220a5a9d2bfe272bed88248c0) feat: Include an option for clients to pass the category id
- [fab39ae](https://github.com/thevickypedia/RuTorrent/commit/fab39ae66c3a21569a9f68003f8f32e5c2bbf9eb) fix: Remove pagination that was resulting in duplicates
- [8d4a10d](https://github.com/thevickypedia/RuTorrent/commit/8d4a10d942f497b432fe493a51a3fc4bcd123ccb) fix: Remove duplicate torrents during multipage searches
- [0657c96](https://github.com/thevickypedia/RuTorrent/commit/0657c96676c5553d4c4bde6b8c315f5f33c1bedc) chore: Update release notes for v0.7.2

v0.7.2 (10/17/2026)
-------------------
- [eb186d2](https://github.com/thevickypedia/RuTorrent/commit/eb186d228af2f89ecbd9d125ff3468f519f3570c) chore: Release ``v0.7.2``
- [fd5fd31](https://github.com/thevickypedia/RuTorrent/commit/fd5fd31d0dd884ab5562a0e9d504f1b7322a2952) docs: Update README.md
- [3821c09](https://github.com/thevickypedia/RuTorrent/commit/3821c096d6903232ff109c9b1d709f1d6c2a18c0) perf: Reduce default worker count from available CPUs to 2
- [28e9159](https://github.com/thevickypedia/RuTorrent/commit/28e9159e5db2ecdc16f7a007e60e950da4e5e78f) fix: Update conflicting ``default_max_pages`` option for ``GET /search``; and reduce default ``max_trackers``
- [97e78ab](https://github.com/thevickypedia/RuTorrent/commit/97e78abc78c24573a5698ced514b5bd39be7f0ba) refactor: Remove logging when torrents are found in memory
- [faa0433](https://github.com/thevickypedia/RuTorrent/commit/faa04337c7ac746a808f6900557d8a190251ab5a) refactor: Change explore endpoint to ``GET /search`` to avoid conflicts with Qbit
- [3bb8474](https://github.com/thevickypedia/RuTorrent/commit/3bb84745fe9515b98743251bb93ada1682487323) chore: Update release notes for v0.7.1
- [95069d5](https://github.com/thevickypedia/RuTorrent/commit/95069d50870ca4d24e98e5d54d338de4900be676) style: Increase overall footer size; add hyperlink to swagger and adjust title sizing
- [b6167b7](https://github.com/thevickypedia/RuTorrent/commit/b6167b7324c3b920fc12849beabc42b381db43da) perf: Re-use trackers from search functionality as a fallback for payload resolver
- [5535840](https://github.com/thevickypedia/RuTorrent/commit/55358402f082e818e5b85ef115c807846b776c25) refactor: Move ``GetTorrents`` payload to use ``serde_default`` instead of manual parsers

v0.7.1 (10/17/2026)
-------------------
- [57bc9df](https://github.com/thevickypedia/RuTorrent/commit/57bc9df86db0db9154d6d3311957f0fbc491bda4) chore: Release ``v0.7.1``
- [0803565](https://github.com/thevickypedia/RuTorrent/commit/08035656a7ff6daadb580649465bc238e52b6fdc) chore: Update README.md
- [a7f4b14](https://github.com/thevickypedia/RuTorrent/commit/a7f4b14022a7b838b71c012ec64fede601031495) perf: Remove hard-coded upper bound for trackers and move ``trackers_file`` env var to config
- [86ae6c3](https://github.com/thevickypedia/RuTorrent/commit/86ae6c3cb968e1ce91de74fb6eeb386d8bdd6238) feat: Create a robust solution for trackers
- [2273ad3](https://github.com/thevickypedia/RuTorrent/commit/2273ad3b0c407619a145a6afbee8ee581b43bfa3) chore: Update release notes for v0.7.0

v0.7.0 (10/17/2026)
-------------------
- [d1a494f](https://github.com/thevickypedia/RuTorrent/commit/d1a494fcab3db981f2ed6616585c3ebb3fbe32bd) chore: Release ``v0.7.0``
- [866069b](https://github.com/thevickypedia/RuTorrent/commit/866069b22a32ad6e7b76304cb5918ae7268c4764) refactor: Cleanup ``rbay`` references
- [cf00d65](https://github.com/thevickypedia/RuTorrent/commit/cf00d65d09ebe846070a7b77efa67c9c23dfd09d) fix: Hardcode trackers to avoid stalling downloads
- [1a9205a](https://github.com/thevickypedia/RuTorrent/commit/1a9205a3673bb715959fda4a216703e9534bb223) chore: Add primary key for hash in the DB migration guide
- [40bb4fe](https://github.com/thevickypedia/RuTorrent/commit/40bb4fe0fbb740755d10feb2725ad6d1fcdd0637) feat: Allow directly downloading from the explore page
- [67d3c84](https://github.com/thevickypedia/RuTorrent/commit/67d3c84c0a3acf60c5f9ec5f57152e7f25c25957) fix: Keep explore filter input mounted during result updates; set ``maxPages`` to 1 by default
- [ed9b22b](https://github.com/thevickypedia/RuTorrent/commit/ed9b22b11b003537ee90792db20c514424e64dc1) feat: Add UI controls to explore torrents, view as a table and copy magnet links to clipboard
- [a066581](https://github.com/thevickypedia/RuTorrent/commit/a066581663e7139c12a6dff6e32deab514f72db8) refactor: Improve logging and rename ``strict_mode`` to ``strict``
- [274820a](https://github.com/thevickypedia/RuTorrent/commit/274820a60db27f572bc76c970a91efa7a4501167) style: Improve search UX and refactor torrent UI
- [f49e776](https://github.com/thevickypedia/RuTorrent/commit/f49e7766b32323b8fb996c163cfdf6ecf2266855) docs: Add docstrings
- [495f49e](https://github.com/thevickypedia/RuTorrent/commit/495f49e90133152f8b39dba88eb3c28c91157c2e) feat: Allow users to change the tor scheme; rename base module
- [64a7934](https://github.com/thevickypedia/RuTorrent/commit/64a79342e9d8ac9cdf087362d904efdf8dd2b627) perf: Log Tor IP and include the results' length in the response header
- [2b80f2b](https://github.com/thevickypedia/RuTorrent/commit/2b80f2bcdab21ca212efd55aee6e018f4ce01345) perf: Simplify the logic to check tor connection stats and make search params more logical
- [35a8564](https://github.com/thevickypedia/RuTorrent/commit/35a8564a7355dce42e4b459878a993e2d4573d12) refactor: Move new search schema into ``api.schema`` module; use metadata for package version
- [1a2d36b](https://github.com/thevickypedia/RuTorrent/commit/1a2d36b30bae22e6b103db955cf4ede13ebe7cc0) feat: Create search option for torrents with ``tor`` proxy support
- [c6aa106](https://github.com/thevickypedia/RuTorrent/commit/c6aa10667fbaad6b3897fbd17cb2ee3ff72350ee) chore: Update release notes for v0.6.1

v0.6.1 (10/16/2026)
-------------------
- [f36c909](https://github.com/thevickypedia/RuTorrent/commit/f36c90958d015ff786d9e43d0eeaf9b4f4d99ff4) chore: Release ``v0.6.1``
- [9999e21](https://github.com/thevickypedia/RuTorrent/commit/9999e217cb62df3be4f2e857c496826648835c1a) feat: Add search recommendations in the UI
- [4fd241e](https://github.com/thevickypedia/RuTorrent/commit/4fd241e09f209dceb4a37aaf574c71a2fe9b1a87) feat: Add a search option in the UI
- [656358c](https://github.com/thevickypedia/RuTorrent/commit/656358c60be38c29f070cbebef7c5304e3f7d946) chore: Update release notes for v0.6.0

v0.6.0 (10/15/2026)
-------------------
- [8bc9cbb](https://github.com/thevickypedia/RuTorrent/commit/8bc9cbb671185a425051ccfd81d1fb64be479bad) chore: Release ``v0.6.0``
- [42fd5d2](https://github.com/thevickypedia/RuTorrent/commit/42fd5d20d614721d2bd1d07d015c58a9beaa1bf1) chore: Add a Python script to help with database migration
- [eddd7e1](https://github.com/thevickypedia/RuTorrent/commit/eddd7e1e7b71ad7f58f2008f4081a21093452878) perf: Replace timezone aware datetime with an epoch timestamp that UI can convert to client's timezone
- [3649d42](https://github.com/thevickypedia/RuTorrent/commit/3649d422998eb66e303955d7d94435412d5e9478) style: Include a new column in the UI to show ``added`` datetime
- [74e092c](https://github.com/thevickypedia/RuTorrent/commit/74e092c20cda2169fee6a8f9f7d4967529383fd1) feat: Add a timezone aware timestamp for the backend
- [e2099c3](https://github.com/thevickypedia/RuTorrent/commit/e2099c31851cc824c372a20f1ffc15bca622759b) perf: Escape remote path to make destination OS-agnostic
- [8c266f4](https://github.com/thevickypedia/RuTorrent/commit/8c266f4ce9fd54c587b8c8a3f60f2fdb7d3a6daf) chore: Update release notes for v0.5.0

v0.5.0 (10/13/2026)
-------------------
- [e374788](https://github.com/thevickypedia/RuTorrent/commit/e374788fc7032e8d90713c58c38f5f98f6ef99f4) chore: Release ``v0.5.0``
- [e465158](https://github.com/thevickypedia/RuTorrent/commit/e46515868b5067f3b40b42874fe641eb733fff8f) chore: Upgrade all dependencies
- [cd3ab0f](https://github.com/thevickypedia/RuTorrent/commit/cd3ab0fcfa3abfb4f5615da6fa1abb39c83b036b) fix: Use a ``safe_basename`` approach to avoid broken rsync for folder names with ``:`` in it
- [8e2b75b](https://github.com/thevickypedia/RuTorrent/commit/8e2b75bf0551cadd0b3c8dee078ad26ea4792716) fix: Replace accidental rsync retry with intentional retry logic
- [879356e](https://github.com/thevickypedia/RuTorrent/commit/879356e5222f7e7dcc67c09f48ea8697222f180d) refactor: Add helper function to improve code reusability in database functions
- [2f937c4](https://github.com/thevickypedia/RuTorrent/commit/2f937c41f7731a7bbeb33323d9c486cd9997dd67) perf: Add a constant time check for authentication
- [bece616](https://github.com/thevickypedia/RuTorrent/commit/bece616b8db272c0a07bb11611c57a451a68e6f6) perf: Avoid raw panics during startup and auth checks
- [98263b5](https://github.com/thevickypedia/RuTorrent/commit/98263b5c3337aa1957bb5704c3758bbe5cf1367c) perf: Sanitize ``save_path`` when extracted from qBitAPI
- [78c0800](https://github.com/thevickypedia/RuTorrent/commit/78c08009e41aab0ceb9a4b125c57c77bd10ac9c8) perf: Avoid stdout/stderr draining doing a deadlock on transfer
- [cf802c8](https://github.com/thevickypedia/RuTorrent/commit/cf802c806cfd2d369f04affa7cd3415cf778ab97) perf: Avoid one bad magnet link wiping the entire batch when resolving payload
- [1b2d871](https://github.com/thevickypedia/RuTorrent/commit/1b2d87179e2b062d8355fedc6a206b656704c0cc) perf: Avoid full tracker deserialization on every hop in background task for exist check logic; guard ``error`` state check after verifying terminal state
- [7cd630f](https://github.com/thevickypedia/RuTorrent/commit/7cd630fbe8713035c633019fa9d0116af3bbca95) perf: Avoid full tracker deserialization on every hop in background task for exist check logic
- [a32fa5c](https://github.com/thevickypedia/RuTorrent/commit/a32fa5c540c874db215edc0be53661d1d1d51f88) style: Set ``label`` and ``.field-hint`` to one shared size expressed in ``em``
- [f2cfc21](https://github.com/thevickypedia/RuTorrent/commit/f2cfc21e8ff7e149869955beaef52c7a60c4103a) refactor: Remove code redundancies
- [ccedfb5](https://github.com/thevickypedia/RuTorrent/commit/ccedfb5f1bdc68479d04c2f3b6cbfcfe400cd27b) perf: Deserialize individual fields for tracker to avoid one bad field resulting in a default value
- [903b689](https://github.com/thevickypedia/RuTorrent/commit/903b6892d2d7c0720c6d4b91273a1ccee5151a08) perf: Add suggestions made by clippy
- [6e73ee6](https://github.com/thevickypedia/RuTorrent/commit/6e73ee601dfd6cab61c34c3806edbd654ce1f74a) style: Update some UI context for readability
- [26bb643](https://github.com/thevickypedia/RuTorrent/commit/26bb6439e014e92e7cb5c7fdef2e961e8e28f75f) perf: Parse fields required from qBitAPI and use a struct instead of raw JSON value
- [3c60ded](https://github.com/thevickypedia/RuTorrent/commit/3c60ded1e2806e9ee41ed1b93d01d60c797d9c03) refactor: Move all env vars and defaults to dedicated mods
- [cdc457a](https://github.com/thevickypedia/RuTorrent/commit/cdc457ac6bbfeba23bd979dc77f04d83828542a5) perf: Avoid missing ``magnet_uri`` and ``save_path`` for offline loads into qBitAPI
- [927d4b7](https://github.com/thevickypedia/RuTorrent/commit/927d4b72830eaf60180a83647c548c9f766a5a54) perf: Replace transient in-memory state with DB as one-source of truth
- [4e8c97c](https://github.com/thevickypedia/RuTorrent/commit/4e8c97c11d254327f75ff99c3f35748e923e8788) refactor: Move all functions into individual mods to avoid code cluttering
- [9f441de](https://github.com/thevickypedia/RuTorrent/commit/9f441de9a28f878eb302e69a48e7849d0e421597) fix: Avoid torrents being stuck in a stale state even after deleting in the UI
- [56a17a5](https://github.com/thevickypedia/RuTorrent/commit/56a17a5c723ef7b3100c4744398d3e07a2df95a7) fix: Address stale state for resumed torrents in the UI
- [42ff787](https://github.com/thevickypedia/RuTorrent/commit/42ff7875082d730eed1e5fbe6c89a1e3866579d7) feat: Include an option to pause and resume the download from the UI
- [8ab98c2](https://github.com/thevickypedia/RuTorrent/commit/8ab98c2b5337375ef3271e9bd48a6b69a8112a08) feat: Include an info (``i`` icon) modal to display the status information
- [53f2656](https://github.com/thevickypedia/RuTorrent/commit/53f2656bc09822f1a74053cc2434f91222fad97c) perf: Include a max error counter for qBit session re-creation and avoid skipping updates when pending and state are empty
- [003d872](https://github.com/thevickypedia/RuTorrent/commit/003d872d306763fc5205e2016b16b6efb6827d1f) feat: Include an option to retry download/transfer for failed torrents; sync qbit torrent statelessly
- [c07fea6](https://github.com/thevickypedia/RuTorrent/commit/c07fea602c1a3669bb77c4c6ff242345ee63c20e) refactor: Remove ``data_storage`` as an option and set it to default
- [9c1bef5](https://github.com/thevickypedia/RuTorrent/commit/9c1bef5e24390cf85ba27b6ad342970100e9416e) chore: Add a database troubleshooting guide
- [e594e68](https://github.com/thevickypedia/RuTorrent/commit/e594e6834d2173f61d12e1aa24a7501ea33153f9) feat: Include an option to choose ``delete-files`` in the UI
- [62fce42](https://github.com/thevickypedia/RuTorrent/commit/62fce424843e1c0c1f945b7ef6805e425890de4d) chore: Update release notes for v0.4.1

v0.4.1 (08/07/2026)
-------------------
- [2cd96ed](https://github.com/thevickypedia/RuTorrent/commit/2cd96ed618e15511b072cbf6fa1785b30ce7b16f) chore: Release ``v0.4.1``
- [9b194ea](https://github.com/thevickypedia/RuTorrent/commit/9b194ead9f663b2168bbede8e2a12ff0bd50589a) perf: Persist state during every status transition and upsert immediately when copy fails
- [f11ed7f](https://github.com/thevickypedia/RuTorrent/commit/f11ed7fd14e71f106dee892d8dc1e9a28a10e220) chore: Bump dependencies
- [11d2f17](https://github.com/thevickypedia/RuTorrent/commit/11d2f17f1caae760b4579df061323c219ecee882) style: Update label for ``rsync`` connection timeout in re-download or re-transfer modal
- [1b45cf1](https://github.com/thevickypedia/RuTorrent/commit/1b45cf1268e2e135dedba159874fc505949c0fe9) fix: Avoid failing on retry in case of manual deletion
- [4d9c15c](https://github.com/thevickypedia/RuTorrent/commit/4d9c15c20e028f4c3db9c92501987bbaca593f0a) chore: Update release notes for v0.4.0

v0.4.0 (08/03/2026)
-------------------
- [a3da1f4](https://github.com/thevickypedia/RuTorrent/commit/a3da1f4193febfb510b584413b0f63e56f6633aa) chore: Release ``v0.4.0``
- [5019db1](https://github.com/thevickypedia/RuTorrent/commit/5019db174a319b572fb364f1d9bdceba5542a294) docs: Update README.md
- [c2b5865](https://github.com/thevickypedia/RuTorrent/commit/c2b586511b4a4b58d67c946d817b06744e3988a6) fix: Remove stale status when re-download is initiated
- [ec86aa8](https://github.com/thevickypedia/RuTorrent/commit/ec86aa8b325bb392a80c0e675e7cd4450b3f41fd) fix: Disable retry transfer option when delete files were set to true and prune deleted files' directory
- [d6db452](https://github.com/thevickypedia/RuTorrent/commit/d6db452dc2ab2cc3f523c0b6e2f04a2a889d85a6) feat: Retain all torrents in the UI with an ability to restart download and/or rsync
- [fa81740](https://github.com/thevickypedia/RuTorrent/commit/fa8174080956f4a1ca5138b4a2f0254648e9120f) feat: Keep track of historical downloads using ``data_storage`` env var
- [8982190](https://github.com/thevickypedia/RuTorrent/commit/89821902195cea5351210282d195152976cb6020) refactor: Add more descriptive downstream errors in the WebUI
- [9053b09](https://github.com/thevickypedia/RuTorrent/commit/9053b0978a2aa18dc48e6ccca660bb489b420dae) chore: Simplify nginx proxy setup for standalone WebUI
- [ce3ad4a](https://github.com/thevickypedia/RuTorrent/commit/ce3ad4a098d144bace1f96dfa553074857767e4f) fix: Trim ``save_path`` and ``remote_path`` to avoid an edge-case spacing issue
- [6f0e9a8](https://github.com/thevickypedia/RuTorrent/commit/6f0e9a826083d28044f03e1e5d590bd1d95b7365) chore: Update standalone docker command to use curl for downloading WebUI template and support custom port for WebUI
- [ae66cf1](https://github.com/thevickypedia/RuTorrent/commit/ae66cf160426b9b1d8f2e927a41549763d1eee25) chore: Update standalone nginx proxy config to include ``/retry`` endpoint
- [fe5afac](https://github.com/thevickypedia/RuTorrent/commit/fe5afaccb9fdd0163a81ce9e5a39d32cd36d4032) chore: Update release notes for v0.3.1

v0.3.1 (05/25/2026)
-------------------
- [8f62cc9](https://github.com/thevickypedia/RuTorrent/commit/8f62cc96f19790bc2d7fa9821dcd08fc8fb723ed) chore: Release ``v0.3.1``
- [66e437f](https://github.com/thevickypedia/RuTorrent/commit/66e437fb4573b48f98da09e1e1197373504c4475) docs: Update README.md
- [6f9cee0](https://github.com/thevickypedia/RuTorrent/commit/6f9cee015559ea591d1e81f83eb5196f47479fe3) perf: Pause polling ``GET /torrent`` when any modal is opened
- [82a1ce7](https://github.com/thevickypedia/RuTorrent/commit/82a1ce728eddd28539105c4258fe93fb8bbafc9a) refactor: Update code comments and remove TODOs
- [dbc4ab8](https://github.com/thevickypedia/RuTorrent/commit/dbc4ab86d7618d5efa7607385d85e04c66cd17cd) feat: Include a specific status to distinguish download-only vs download+rsync and enable ``POST /retry`` for any finished status in the WebUI
- [47eaf48](https://github.com/thevickypedia/RuTorrent/commit/47eaf48e9662d5605843897c2ac5493c1e9508fa) feat: Include an option to start transfer for downloaded torrents, set timeouts for WebUI requests, and add toast messages for failures
- [57f255d](https://github.com/thevickypedia/RuTorrent/commit/57f255dd0d92d059b7e4eb2f2eb606e8fcd8d5a4) chore: Update release notes for v0.3.0

v0.3.0 (05/25/2026)
-------------------
- [f433aef](https://github.com/thevickypedia/RuTorrent/commit/f433aef783536b68d99c4f6552692844d3c1c177) chore: Release ``v0.3.0``
- [9ca2123](https://github.com/thevickypedia/RuTorrent/commit/9ca2123990628142369f7ab6e0f430f72122a266) chore: Update requirements
- [f282c66](https://github.com/thevickypedia/RuTorrent/commit/f282c66ff6850348563f0e253aafeb62a1a2d6f1) docs: Update docstrings
- [eea445c](https://github.com/thevickypedia/RuTorrent/commit/eea445c851d5306c814904a77d9ae55f52d2aed7) feat: Add a new feature to set ``rsync_timeout`` for SSH
- [d15f085](https://github.com/thevickypedia/RuTorrent/commit/d15f0859f21357133c1d8ab379d8f3f42f81b8d5) lint: Refactor codebase
- [77e2da1](https://github.com/thevickypedia/RuTorrent/commit/77e2da188add0093f159b7441c22b50b5ae870a4) feat: Display a retry modal in the WebUI with custom data to override
- [15dca82](https://github.com/thevickypedia/RuTorrent/commit/15dca82517e274e057047f37d670d04ceba71d89) perf: Set connection timeout for rsync
- [3e4c952](https://github.com/thevickypedia/RuTorrent/commit/3e4c95260240d9949e3245dfa71fc6d8330925a6) fix: Fix the condition to display QBitAPI localhost warning
- [394b76c](https://github.com/thevickypedia/RuTorrent/commit/394b76c36512d7ed7baa0bb968f7f56fab49ec1b) feat: Allow a payload for ``POST /retry`` endpoint override rsync parameters
- [bb47d9a](https://github.com/thevickypedia/RuTorrent/commit/bb47d9a112e5c7086fc379aa5b1a18a88a450288) feat: Include an option to retry via the WebUI
- [d5ea3b8](https://github.com/thevickypedia/RuTorrent/commit/d5ea3b865cf824650c8531c0d0ae0aef4ccb43c2) feat: Add a new feature to retry failed rsync
- [aa4a96e](https://github.com/thevickypedia/RuTorrent/commit/aa4a96e251ca5faa221b16ce4f4b48698057512c) fix: Display missing sort option for mobile phones
- [4f180b0](https://github.com/thevickypedia/RuTorrent/commit/4f180b0b4824752d7b8355a8294d1a61bd99af5c) feat: Prompt a confirmation dialog before performing ``/DELETE torrent`` in the WebUI
- [064080d](https://github.com/thevickypedia/RuTorrent/commit/064080d67137c7d05c15de5c8896ba2507ca4f8f) style: Upgrade the sorting view in the WebUI
- [bd65fc3](https://github.com/thevickypedia/RuTorrent/commit/bd65fc391ef50eb7321fdd4b9178af0f624bf938) style: Create sortable entries in the UI
- [b4ccb5d](https://github.com/thevickypedia/RuTorrent/commit/b4ccb5da6a295bbe987a756a1b3b70ab6f72030a) refactor: Store session expiry in client side storage to avoid lossing it during hard-refresh
- [c4eef47](https://github.com/thevickypedia/RuTorrent/commit/c4eef4734a96dc1167a3ab690ccd21a15467abfd) style: Update HTML headers for the WebUI
- [6245a6f](https://github.com/thevickypedia/RuTorrent/commit/6245a6f924749587f95451d09279518c36603d15) feat: Create a client side session manager
- [543ed03](https://github.com/thevickypedia/RuTorrent/commit/543ed037c8c44b592305442d31f5a043ce3444b8) refactor: Replace manual copy of index template with run-time download from GitHub for standalone UI
- [e3558d9](https://github.com/thevickypedia/RuTorrent/commit/e3558d98b0315bc513eb4c95e4bb60a4d55282d8) chore: Update release notes for v0.2.0

v0.2.0 (05/24/2026)
-------------------
- [72b94c6](https://github.com/thevickypedia/RuTorrent/commit/72b94c6af67797887a073fb429dd44079eb13a79) chore: Release ``v0.2.0``
- [dceb361](https://github.com/thevickypedia/RuTorrent/commit/dceb36149dadaf8c32ca5c012cd1c8998246edc0) docs: Update documentation for macro rules
- [f6a5fb1](https://github.com/thevickypedia/RuTorrent/commit/f6a5fb173fc4b689dd164dcab77a6397386019e7) lint: Refactor code base
- [ca718f8](https://github.com/thevickypedia/RuTorrent/commit/ca718f8e1b29405342baa63ac9a6976919b3eb58) docs: Update README.md
- [b18179a](https://github.com/thevickypedia/RuTorrent/commit/b18179a092f100fe332f1bfd66809bf0e84e95b1) feat: Allow timeouts to be configured via env vars
- [0ff1114](https://github.com/thevickypedia/RuTorrent/commit/0ff1114ddb276ede2c86f0d3e5ee6b4dfd800491) refactor: Change the warning/error macro rules along with an error message for QBitAPI auth error during startup
- [c520978](https://github.com/thevickypedia/RuTorrent/commit/c520978ff780a12d3c86db84d099c52698017549) perf: Raise a warning if QBitAPI is not a known localhost
- [0bf386a](https://github.com/thevickypedia/RuTorrent/commit/0bf386a61c60e0016533ade213aa5fe1cb2f0291) refactor: Add ``rutorrent-ui`` to be able to run the UI independently with a lightweight nginx container
- [b248125](https://github.com/thevickypedia/RuTorrent/commit/b2481254e10e8e76ce24091c02caced1ee9122d3) perf: Remove CORS middleware settings
- [49a42a7](https://github.com/thevickypedia/RuTorrent/commit/49a42a7cbccfcd628b07de6dafd2252b754a08e3) perf: Set auth header for UI in a conventional way
- [8892757](https://github.com/thevickypedia/RuTorrent/commit/88927572c445c859f7edd644108f821d1b943636) docs: Update docstrings for UI
- [fbb4612](https://github.com/thevickypedia/RuTorrent/commit/fbb4612d65fa54f450b98d3c7822142a9fec963b) perf: Ignore empty optional fields from torrent payload in the UI
- [0375634](https://github.com/thevickypedia/RuTorrent/commit/037563476f42c46b565856e69296f349f22c41e1) refactor: Update logging for rsync action in ``PUT /torrent`` API
- [e4f6bde](https://github.com/thevickypedia/RuTorrent/commit/e4f6bdeff02462fa3bdf07f2c5fa25d60355fe45) fix: Avoid showing the UI when ``username`` and ``password`` are not set via env vars
- [45814a2](https://github.com/thevickypedia/RuTorrent/commit/45814a240ab72c1f566d5a61a8c9db3282929d6a) fix: Make sure ``lastUpdated`` doesn't get skipped during fetch ``GET /torrent``
- [aef3f62](https://github.com/thevickypedia/RuTorrent/commit/aef3f62f316d718c5901ce45173e8ce88c83e332) refactor: Remove ``minijinja`` requirement and replace ``version`` with ``GET /version`` API call
- [5631c5e](https://github.com/thevickypedia/RuTorrent/commit/5631c5eee2dbdb7c58a91958ca22b56e791bfabb) feat: Include CORS access controls for the web-ui
- [26ed45b](https://github.com/thevickypedia/RuTorrent/commit/26ed45bc1ff5a6ac2bb4c638b067f2f768f48e00) refactor: Convert response handler for QB to structured enum
- [0d34009](https://github.com/thevickypedia/RuTorrent/commit/0d340090b5933188b7500a6f6c1f87c0a42d01e3) style: Include support for mobile devices
- [76086e4](https://github.com/thevickypedia/RuTorrent/commit/76086e4d9911bff5e3a3ce8d09cfc4fca44f597f) feat: Include a ``logout`` button and custom refresh drop down
- [ca04c19](https://github.com/thevickypedia/RuTorrent/commit/ca04c195f436468bd9629d1d12562b61bfdd1431) feat: Add a username + password protected UI to manage torrents
- [3512777](https://github.com/thevickypedia/RuTorrent/commit/35127777b26e65eef7d2f604e190f3032ab6b46c) chore: Update release notes for v0.1.5

v0.1.5 (05/16/2026)
-------------------
- [ec75612](https://github.com/thevickypedia/RuTorrent/commit/ec756120aa2d3bd12aa541b82c8c0fc65fd3d3d0) chore: Release ``v0.1.5``
- [1d6ff16](https://github.com/thevickypedia/RuTorrent/commit/1d6ff16acae8b046409e9d6913701bdff995c8cc) perf: Remove progress tracking for ``Copying`` status since it is unreliable
- [8326e92](https://github.com/thevickypedia/RuTorrent/commit/8326e92fe450d840035986656c2a8b38bc6a3121) chore: Fetch ``progress`` of download only when needed
- [f1bf14c](https://github.com/thevickypedia/RuTorrent/commit/f1bf14c8bccce7032306f665374181eaa5224f5d) chore: Improve response message for ``PUT /torrent`` endpoint
- [d9af7df](https://github.com/thevickypedia/RuTorrent/commit/d9af7df867658b03f51d49315a333f842990a64f) refactor: Move background tasks and its support functions to a dedicated module
- [70e12c8](https://github.com/thevickypedia/RuTorrent/commit/70e12c8fac59fa1692ceeac24d0f91d216cad553) perf: Re-architecture ``save_path`` to avoid mismatches during ``rsync`` and replace with a fixed value that is guaranteed to exist
- [5208d2e](https://github.com/thevickypedia/RuTorrent/commit/5208d2e505086e4be888af501a95e42a7936f050) chore: Update release notes for v0.1.4

v0.1.4 (05/10/2026)
-------------------
- [f32e2f9](https://github.com/thevickypedia/RuTorrent/commit/f32e2f9e0039120bf8c1f598eeddf2c4f07e53ec) chore: Release ``v0.1.4``
- [6b6107c](https://github.com/thevickypedia/RuTorrent/commit/6b6107cc74f584fdc6d4d2a2be9226845ff9e770) chore: Remove ``micro`` version pinning in project metadata
- [cf1be79](https://github.com/thevickypedia/RuTorrent/commit/cf1be79cf352e3d2d6cfda4f2395358880b61114) perf: Improve error handling for run-time errors
- [542bae4](https://github.com/thevickypedia/RuTorrent/commit/542bae4b4780236043e287ac14e999db8dc1706a) chore: Update dependencies
- [3535ede](https://github.com/thevickypedia/RuTorrent/commit/3535edecafeb21a3a03d8907f6251914606bbfd4) chore: Update release notes for v0.1.3

v0.1.3 (05/09/2026)
-------------------
- [2b85f31](https://github.com/thevickypedia/RuTorrent/commit/2b85f31136ca50f6f5659be1eed2d24c4929e764) chore: Release ``v0.1.3``
- [705f1cc](https://github.com/thevickypedia/RuTorrent/commit/705f1cc05542e2bea0dbd4d1af29b295b1540d00) docs: Update documentation and project metadata
- [40ffd00](https://github.com/thevickypedia/RuTorrent/commit/40ffd00f026044bfa625fe657b3624406c942409) ci: Update GHA to release to ``crates.io``
- [71238c7](https://github.com/thevickypedia/RuTorrent/commit/71238c74bb080edc7dbb3b74504399b1f4a86808) docs: Update docstrings
- [cf5a493](https://github.com/thevickypedia/RuTorrent/commit/cf5a493a95c64faa055bcda57c094ad9e61eb8a5) fix: Preserve existing OpenAPI components in ``utoipa`` modify hook
- [24fe1da](https://github.com/thevickypedia/RuTorrent/commit/24fe1da81fa83387764e0b6fb6d62513f0d71e02) ci: Update GHA step for release notes and push latest release notes manually
- [f81d3f3](https://github.com/thevickypedia/RuTorrent/commit/f81d3f32d0b8a2a5394d4fdc8ad859255dd8413a) chore: Update release notes for v0.1.2

v0.1.2 (05/08/2026)
-------------------
- [587d031](https://github.com/thevickypedia/RuTorrent/commit/587d0316b527e5da629e2ead066ba729379b7255) chore: Release ``v0.1.2``
- [23e3a04](https://github.com/thevickypedia/RuTorrent/commit/23e3a04539c3a712a78466487a8b7f1a454d8c68) docs: Update README.md
- [3548b17](https://github.com/thevickypedia/RuTorrent/commit/3548b17acfc079c04ea4aaa640804a3a18450dff) fix: Remove redundant error message for invalid ``log`` env var
- [ecf4e9d](https://github.com/thevickypedia/RuTorrent/commit/ecf4e9dcdbe5e0d4e8201cea449311995fc49d6e) feat: Include optional file logger
- [cb40547](https://github.com/thevickypedia/RuTorrent/commit/cb405474b6aa06e40eef311cb3f2e3986bef3b7b) chore: Update release notes for v0.1.1

v0.1.1 (05/08/2026)
-------------------
- [8adffd3](https://github.com/thevickypedia/RuTorrent/commit/8adffd3f1aeb5d235cbcdbe368ac79731e2418e5) chore: Release ``v0.1.1``
- [42342ac](https://github.com/thevickypedia/RuTorrent/commit/42342ac7ec38de96b69114ae63ddf09b754236ed) perf: Simplify ``read_db`` CLI arg
- [d9bf653](https://github.com/thevickypedia/RuTorrent/commit/d9bf653cce949cad747f8c0bb4ec9221d09845a9) feat: Create a CLI parser and MetaData object to get and parse CLI inputs
- [13155c7](https://github.com/thevickypedia/RuTorrent/commit/13155c75198312610a05d174f24992e66a3db02c) feat: Include a custom script to read the database
- [0c81835](https://github.com/thevickypedia/RuTorrent/commit/0c81835b9b71c2aca82ca2e308597d45ecbf2fd0) feat: Extend database storage for pending torrents
- [9fe9205](https://github.com/thevickypedia/RuTorrent/commit/9fe9205a864112a1acf8e6f0e6eaa84e2a02a519) feat: Add a new database client to store shared state for persistence
- [d2856f0](https://github.com/thevickypedia/RuTorrent/commit/d2856f001fc14c506b90bc2dcbd15c87e1fd21d3) chore: Update release notes for v0.1.0

v0.1.0 (05/07/2026)
-------------------
- [f09aeee](https://github.com/thevickypedia/RuTorrent/commit/f09aeee171096bc994a22a3aed32b925373d70b5) chore: Release ``v0.1.0``
- [9fa65ed](https://github.com/thevickypedia/RuTorrent/commit/9fa65ed71af9853c1393271ff7f94ca6ebc6a6ab) docs: Update README.md
- [429592b](https://github.com/thevickypedia/RuTorrent/commit/429592b807ac1d282fb14a9acf473271ce20653d) fix: Handle an edge case for ``db`` insertion where QBitAPI may have multiple tags
- [7df0c9a](https://github.com/thevickypedia/RuTorrent/commit/7df0c9a0af9be6646b707561ed446d0e127e076b) perf: Simplify architecture for rsync target and tracker
- [8a7c1cb](https://github.com/thevickypedia/RuTorrent/commit/8a7c1cbc2ac7a71e9330753a34b957e90cea5c7b) perf: Remove batch mode for rsync
- [5e61707](https://github.com/thevickypedia/RuTorrent/commit/5e61707e419f7caa0b8eb520f0b520d0b95340db) feat: Include a new option to delete after copy for ``PUT /torrent`` endpoint
- [5417dfe](https://github.com/thevickypedia/RuTorrent/commit/5417dfe1208a546b47a8f0d22184698465f2c274) refactor: Rename QBitAPI references to honor appropriate naming convention
- [28ba682](https://github.com/thevickypedia/RuTorrent/commit/28ba682692fa2bb969321a3b3a23aa0900738dbd) docs: Update README.md
- [81468a0](https://github.com/thevickypedia/RuTorrent/commit/81468a07e8eba33d98ce79644a1c60d4a7a34d24) docs: Update README.md
- [35c3942](https://github.com/thevickypedia/RuTorrent/commit/35c39428fdc94af66d8665ebfdff4ad9dbbc47f0) perf: Simplify error handling for notification service
- [5420594](https://github.com/thevickypedia/RuTorrent/commit/5420594d8d9ab5629fd153a3af5eb2a51d82b58b) feat: Add a new feature to send telegram notifications
- [d28767d](https://github.com/thevickypedia/RuTorrent/commit/d28767d23f9e22b9c7f425520cafb584e914c80c) docs: Update README.md
- [16c3776](https://github.com/thevickypedia/RuTorrent/commit/16c3776958e51182f7c30b54bbda8f0d1f94eebe) feat: Include notifications for failed transfers
- [f598004](https://github.com/thevickypedia/RuTorrent/commit/f598004272a4ed98de3410cee37c2aa137ceb919) refactor: Remove ``Option`` on ``RsyncTarget`` to simplify code
- [1089eab](https://github.com/thevickypedia/RuTorrent/commit/1089eab9065208e31c712d88cd446de3be15c1e5) feat: Include notifications via NTFY
- [3e47a7b](https://github.com/thevickypedia/RuTorrent/commit/3e47a7bad546029da19344552a4e416df29aa54e) docs: Update docstrings and README.md
- [387cb44](https://github.com/thevickypedia/RuTorrent/commit/387cb44b610cb98ef450a66fb13962293e33967a) perf: Strip ``/`` suffix from QBitAPI url during startup
- [4689722](https://github.com/thevickypedia/RuTorrent/commit/468972220e2418681227d2830e99a2bd0844cd0c) refactor: Update swagger logic to a dedicated module
- [525364e](https://github.com/thevickypedia/RuTorrent/commit/525364ea7be99d4742bb0ebb4c18d6745dbb3479) feat: Include ``apikey`` based authentication mechanism
- [c4f8f1a](https://github.com/thevickypedia/RuTorrent/commit/c4f8f1a00b83fd11f081928e4cf31bec7ff32339) feat: Include a swagger UI endpoint
- [d19fd21](https://github.com/thevickypedia/RuTorrent/commit/d19fd211f67da890287a92c3d4466c260c392db4) chore: Update release notes for v0.0.4

v0.0.4 (05/05/2026)
-------------------
- [773bccd](https://github.com/thevickypedia/RuTorrent/commit/773bccd8155b8ef6fe5292841022fe2d510ec1b0) chore: Release ``v0.0.4``
- [3ef3686](https://github.com/thevickypedia/RuTorrent/commit/3ef368684a81bc7e22ec0ec00c1deb73e87db84a) feat: Include an option set the number of workers for ``actix`` API
- [76065b3](https://github.com/thevickypedia/RuTorrent/commit/76065b3979bf032514d3afcab32ae6bcf276beb2) feat: Add an option to set log level
- [fdc32c3](https://github.com/thevickypedia/RuTorrent/commit/fdc32c3b034f1ec0a8533e012481e41a19b33138) perf: Create a client during startup to validate initial auth
- [d32b1f3](https://github.com/thevickypedia/RuTorrent/commit/d32b1f36a9f2321a339e2b7985d14d5df8814549) perf: Avoid making network calls when local db and state is empty
- [bc21bca](https://github.com/thevickypedia/RuTorrent/commit/bc21bca36d5a5ef84c959a06d5b3fed4f43f0adc) perf: Replace time based re-auth mechanism with auth based login attempt
- [95bd967](https://github.com/thevickypedia/RuTorrent/commit/95bd9674ec4201f2f0915394e8bc0916428902ea) perf: Avoid creating a new client for every iteration in worker process
- [c470610](https://github.com/thevickypedia/RuTorrent/commit/c47061038bf37c09e2bfe40af151bba8bb935b32) feat: Add ``/status``, ``/health`` and ``/version`` API endpoints
- [b6305c9](https://github.com/thevickypedia/RuTorrent/commit/b6305c96398dd97a8870c2bb7f889f4954c5e48e) chore: Update application summary in README.md and project metadata
- [a1fc632](https://github.com/thevickypedia/RuTorrent/commit/a1fc63231c88c447519462107f69cb3f087f25db) docs: Update docstrings and README.md
- [1902956](https://github.com/thevickypedia/RuTorrent/commit/1902956166955c04e7361a2d29a046fdf12a20da) feat: Add ``savepath`` as an optional env var and override through ``PUT /torrent``
- [b459924](https://github.com/thevickypedia/RuTorrent/commit/b459924cb16fce0f318024896847de9eec19cb92) chore: Update release notes for v0.0.3

v0.0.3 (05/05/2026)
-------------------
- [f9c8989](https://github.com/thevickypedia/rutorrent/commit/f9c8989193ca90b05818f12ac82a396825ae39b6) chore: Release ``v0.0.3``
- [f4e745c](https://github.com/thevickypedia/rutorrent/commit/f4e745c2e48eab7148ba62e1dd02ee956405d342) chore: Update .gitignore
- [a99b504](https://github.com/thevickypedia/rutorrent/commit/a99b50447a5a63aef46336d281f9d3496794a97f) feat: Resolve case agnostic env vars
- [1300a2e](https://github.com/thevickypedia/rutorrent/commit/1300a2ec4c86860540f8cd3b6a57e175d2ef2138) feat: Avoid passing existing magnet links to QBitAPI
- [a916234](https://github.com/thevickypedia/rutorrent/commit/a916234030766c95a6186f850d50e6e4b314323d) chore: Update release notes for v0.0.2

v0.0.2 (05/04/2026)
-------------------
- [2bdc2f6](https://github.com/thevickypedia/rutorrent/commit/2bdc2f6ebfed819f8e012eee42332562265aa91b) chore: Release ``v0.0.2``
- [301dada](https://github.com/thevickypedia/rutorrent/commit/301dadac8fcb5c651e12bd2da675236fbbb1ae27) feat: Support dotenv files to load env vars
- [d78fc73](https://github.com/thevickypedia/rutorrent/commit/d78fc73e8aca6188a7fb62687f7f557e6f55e606) refactor: Avoid prompts during run-time for rsync
- [fd706c6](https://github.com/thevickypedia/rutorrent/commit/fd706c6bd2e8da4641be40f55349a08aa160e82a) feat: Include an option to set remote host values via env vars
- [4a4eb8b](https://github.com/thevickypedia/rutorrent/commit/4a4eb8b80ca3a8b3c2bdb1f125dfa48f908d3609) chore: Update release notes for v0.0.1

v0.0.1 (05/04/2026)
-------------------
- [73fbeb0](https://github.com/thevickypedia/rutorrent/commit/73fbeb082deac43d50579292ea97f0995f26bcde) chore: Release ``v0.0.1``
- [6364d20](https://github.com/thevickypedia/rutorrent/commit/6364d204bf9a9bd1fa4f32c474886e89fcd5c6d0) ci: Extend GHA to auto generate release notes
- [06f8df8](https://github.com/thevickypedia/rutorrent/commit/06f8df8b25459bc8acf92819599e6e5c97acd760) docs: Update docstrings and restrict release to run only for changes in project metadata
- [02fb894](https://github.com/thevickypedia/rutorrent/commit/02fb8941a0a3693aca16f87ce285ed46edcf7906) ci: Add a GHA workflow to build, test and upload artifact
- [8760de8](https://github.com/thevickypedia/rutorrent/commit/8760de8dc520006747f57b981cefa3788c9db234) refactor: Restructure code base and bump dependencies
- [27528fe](https://github.com/thevickypedia/rutorrent/commit/27528fe917e3cc56e621f383b11a913b74871b5f) feat: Allow ``PUT /torrent`` to function without rsync information
- [dd81f67](https://github.com/thevickypedia/rutorrent/commit/dd81f6761f6cd7b245e5fb13685c4e42bfaa8957) feat: Bring delete functionality back with much defined usage
- [8913b59](https://github.com/thevickypedia/rutorrent/commit/8913b59a7c1f5e2e4788530e5cd93633930fd1b6) refactor: Improve magnet -> rsync receivers mapping
- [48240a0](https://github.com/thevickypedia/rutorrent/commit/48240a0549f15856f79e936b53bd0376d90d802b) refactor: Implement ``UUID`` based name -> hash resolution
- [6050892](https://github.com/thevickypedia/rutorrent/commit/6050892c7dff948d87736724745179e713d61cd8) refactor: Improve code quality and readability
- [ca018ef](https://github.com/thevickypedia/rutorrent/commit/ca018efbb1a3dfb144e66e9cc33ba8f6d080fc93) feat: Replace in-house scp based rsync with battle-tested CLI tool
- [3c757a7](https://github.com/thevickypedia/rutorrent/commit/3c757a74ebdea8ad7d8e8a4928dc74cdc6486742) fix: Fix hash:name resolution issue stalling rsync
- [85fe2cd](https://github.com/thevickypedia/rutorrent/commit/85fe2cd507dc61f3dd94aa2c079789b19a762a65) feat: Include URL specific SSH host, username and password in PUT ``/torrent``
- [d2a33fb](https://github.com/thevickypedia/rutorrent/commit/d2a33fb764e90fcf9a588d7a1aa50d79a8c72ce0) feat: Create an in-house rsync like ssh transactor
- [4e3f6ce](https://github.com/thevickypedia/rutorrent/commit/4e3f6ced2df1feaa13031a837bea40cb7a3a0444) refactor: Simplify client creation and login workflows
- [5a6746f](https://github.com/thevickypedia/rutorrent/commit/5a6746fd4bcf54a6b298a3007d7736780f6a1b80) feat: Implement logger
- [b1cbc3a](https://github.com/thevickypedia/rutorrent/commit/b1cbc3ae02d071ef7790c7bff08ce1283038a66f) refactor: Move all config values to settings.rs and remove dead code
- [6499e35](https://github.com/thevickypedia/rutorrent/commit/6499e3550f476620a4f3e403810c02059a7c61bb) fix: Use torrent name as identifier to resolve the hash for DELETE endpoint
- [2fec3cc](https://github.com/thevickypedia/rutorrent/commit/2fec3cc7fa850b41faefe825ae50f74afb7e715f) feat: Implement full architectured API
- [6d665b7](https://github.com/thevickypedia/rutorrent/commit/6d665b761f910da27660d6197cad6a38d673036c) feat: Move constants to env vars
- [09e659d](https://github.com/thevickypedia/rutorrent/commit/09e659dc156b4cdac09d3d838701c15fe8818807) feat: Include a feature to track progress with multiple URLs
- [93bb5ca](https://github.com/thevickypedia/rutorrent/commit/93bb5ca731c4b1eee3b953dfafa302221410154a) feat: Create a base project to download magnet URLs
- [eba5d9d](https://github.com/thevickypedia/rutorrent/commit/eba5d9d23636489b5b010be83b279dab71f4634e) init: Add a hello-world cargo project
- [ba1203f](https://github.com/thevickypedia/rutorrent/commit/ba1203fc5ce21dd03f0d608333672d4dc1af64ad) init: Add project basics
