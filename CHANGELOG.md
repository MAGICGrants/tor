## Unreleased

* Use rustls with the ring crypto provider for relay connections on every
  platform, instead of native-tls. Android and Linux no longer build or ship
  OpenSSL 3.6.3, whose `openssl-src` line had no update path and whose
  support ends on 2026-11-01. Apple and Windows no longer use the OS TLS,
  so the iOS `security-framework` pin is gone.
* Bump tokio to 1.54.1, async-compression to 0.4.51 (zstd 0.14 with
  zstd-safe 8.2.0, liblzma in place of xz2) and ctutils to 0.4.7, which
  clears the RustSec advisories against tokio 1.50, zstd-safe 7.1, zstd-sys
  2.0 and ctutils 0.4.2. The statically linked xz library now comes from
  liblzma-sys, the crate the new async-compression uses. The audit ignores
  RUSTSEC-2026-0387 (crypto-bigint 0.5), an optional dependency no enabled
  feature compiles.
* Bump hickory-proto (used by Arti's DNS proxy) to 0.26.4, which fixes the
  unbounded allocation when parsing a DNS question section
  (GHSA-jwf5-j4q9-4jj8).
* Bump url to 2.5.9 (RUSTSEC-2026-0592), rustix to 1.1.6
  (RUSTSEC-2026-0486) and secmem-proc to 0.3.9 (RUSTSEC-2026-0591), each
  within its semver range.
* Bump arti to 2.9.0 and its supporting crates to 0.49.0. Tor's directory
  authorities lose `bastet` (possible compromise) and gain `sekhmet`, a
  directory-manager panic on consensus validity times is fixed
  (TROVE-2026-073), and curve25519-dalek moves to 5.1.0 (RUSTSEC-2026-0620).
* Bump rusqlite to 0.42.0, whose bundled SQLite 3.54.1 fixes CVE-2026-119375
  (RUSTSEC-2026-0459): a crafted `-wal` file could make queries return
  uninitialized memory.
* Drop the vendored `saturating-time` 0.5.0 fork. Arti now uses 0.6.0, which
  carries the same Windows clock-resolution fix, and the regression test runs
  against it.
* Update every other crate within its semver range, to releases at least a week
  old. rustls 0.23.49 prefers P-384 over X25519 and P-256 for TLS key exchange,
  and deprecates its ring provider, which stays in use here.
* Hold libc below 0.2.190, which no longer builds for iOS with Arti's sysinfo and
  rand_jitter.
* Bump rlimit to 0.12.0, and the build dependency cbindgen to 0.29.4, which no
  longer depends on the unmaintained atty (RUSTSEC-2024-0375).

## 0.2.0

* Update the example to socks_socket 2.0.0, await Tor shutdown, and show start
  and stop exception text so failures allow a retry. Keep Stop available after
  a failed release and clear errors after success. Ignore asynchronous state
  updates after the widget is disposed. Await SOCKS request writes so async
  write failures reach the example's connection error handler.
  The Bitcoin onion test validates its own field and reports a missing port
  instead of throwing, and every example connection closes its socket or
  HTTP client when the request fails. The buttons follow `Tor.status`, so
  Stop stays available while the native handles are held. The sandboxed
  macOS release build may open network connections and the local SOCKS
  listener, so Tor starts outside debug builds too.

* Bump arti to 2.7.0 and its supporting crates to 0.47.0; the pinned
  toolchain is Rust 1.99.1.
* Vendor a reviewed `saturating-time` 0.5.0 fork under `rust/patches/`, with
  regression coverage for coarse platform clocks. Source builds fetch only
  from crates.io, and the prebuilt source fingerprint covers the patch but
  not Cargo output left by building it on its own.
* Fix `tor_client_bootstrap` and `tor_client_set_dormant` freeing the client
  handle Dart still holds. Add `tor_client_free`; `Tor.stop` now releases the
  client handle.
* Let the OS allocate the SOCKS port while Rust binds the real IPv4 listener,
  removing the probe-then-bind race. The same port is used for optional IPv6
  loopback and returned to Dart while the listeners remain reserved. The SOCKS
  accept loop starts only after bootstrap succeeds.
* **Breaking change for C callers:** `tor_start` returns
  `struct Tor { client, proxy, port }`. The SOCKS listeners are bound but idle
  until `tor_proxy_start(proxy)` is called after a successful bootstrap.
  Dart's `Tor.start` does this for you.
* `Tor.stop` resets the wrapper's state, so Tor can be started again.
* **Behavior change:** give bootstrap a configurable two-minute default
  deadline. Before this release `Tor.start` waited indefinitely for
  bootstrap; pass a longer `bootstrapTimeout` to keep waiting on slow
  networks. A `stop` issued during bootstrap cancels it promptly before
  releasing the native handles.
* Add `tor_client_cancel_bootstrap`. Cancellation is permanent for the
  handle; free it and call `tor_start` again to bootstrap anew.
* `tor_client_bootstrap` returns a `TorBootstrapStatus` code (ok, cancelled,
  timed out, failed, null client) instead of a bool, and Dart maps it without
  matching error text. C enumerators are prefixed with `TorBootstrapStatus_`
  to avoid collisions with application enums; their numeric values and Dart
  names are unchanged. The header also supports C++ callers. A passed deadline throws the new `TorBootstrapTimeout`
  instead of a plain `Exception`; its `timeout` is the `bootstrapTimeout`
  passed to `start`, not the deadline rounded to milliseconds.
* Report Arti's full cause chain on bootstrap failure in the error message
  Dart receives, without repeating a cause already included as the exact
  suffix of its parent's message.
* A null client handle no longer aborts the process: `tor_client_bootstrap`
  returns `NullClient` and `tor_client_set_dormant` does nothing; both set
  the last error message.
* Concurrent `Tor.start` calls with the same raw data directory and timeout
  share one attempt and complete when Tor is ready, or fail together with the
  same error. Other starts queue behind it and either reuse the running
  instance or fail with a `StateError` for a different data directory.
* Release the native client and proxy when bootstrap fails during
  `Tor.start`, instead of leaving the proxy running. Preserve the bootstrap
  error and stack if cleanup also fails; print the secondary cleanup failure
  and expose it through `lastCleanupError` and `lastCleanupStackTrace`.
* `Tor.disable` now stops the proxy like `Tor.stop`; before, it only changed
  the reported status while traffic kept flowing. **API change:** it returns
  a `Future<void>` that can throw on release failure. Await it or attach an
  error handler when calling from a synchronous dispose method.
* Free the state and cache directory strings passed to `tor_start`.
* Add `tor_string_free` and use it to release Rust error messages after
  Dart copies them.
* Strip NUL bytes from Rust error messages instead of panicking across FFI.
* `Tor.stop` now shuts down the client's runtime, releasing its threads and
  its state and cache files, and completes once they are released. Shutdown
  waits up to five seconds for blocking storage work; a write still running
  after that may keep its file open briefly after the future completes. Before,
  every start leaked a client that kept the cache open, so the data directory could
  not be deleted on Windows. If the release itself fails, `stop` throws and
  the next `start` or `stop` retries it before opening a new client. If proxy
  release fails, retain its client too and retry the proxy before freeing it.
* Each client runs on its own runtime with two worker threads, created only
  after the SOCKS port is bound. Before, every `tor_start` built a pool with
  one thread per CPU core, even when the port turned out to be taken.
* `Tor.start` after an unawaited `Tor.stop` restarts Tor instead of returning
  at once and letting the queued stop leave it off. Starts always queue behind
  earlier calls; a start with a different data directory than the running
  instance fails with a `StateError` and leaves it running. A `stop` issued
  while a start is resolving its data directory cancels that start with
  `TorStartCancelled` rather than letting it report success just before the
  stop turns Tor off.
* `Tor.status` stays `on` while releasing a running instance, including when
  release fails and handles remain for retry. Failed startup cleanup stays
  `starting`; the next `start` or `stop` retries teardown before creating a new
  client. Await a successful `stop` before deleting the data directory.
  Status tracks lifecycle transitions and does not detect an unexpected SOCKS
  accept-loop exit after startup. `Tor.port` throws as soon as the proxy has stopped,
  with the message "Tor proxy is not running" instead of "Tor proxy port is
  unexpectedly null"; the type is still `Exception`.
* `tor_proxy_stop` waits for the SOCKS accept loop to exit before returning,
  so the listeners and its reference to the client are released, and Dart
  runs it on a worker isolate.
* Use the data directories literally; names containing `$` or `~` were
  expanded as variables and rejected.
* When the OS assigns the SOCKS port and its IPv6 loopback twin is held by
  another process, try up to three more ports, then fail to start with an
  error saying the twin stayed occupied. Serving IPv4 alone there would let
  clients that resolve `localhost` to `::1` reach the other process. IPv4-only
  loopback is used only when IPv6 is unavailable on the host. A caller-requested
  non-zero port is not retried, and start fails if its IPv6 twin is held by
  another process. Dart always passes zero, so only direct C callers see this.
* Start on Windows hosts with IPv6 disabled. Winsock reports the missing
  address family as `WSAEAFNOSUPPORT`, which was not recognized, so
  `Tor.start` failed instead of serving IPv4 loopback.
* Reject bootstrap timeouts under one millisecond before starting the native
  client.
* `Tor.start` asynchronously creates the data directory and resolves its
  physical path inside the queued start before comparing it with the running
  instance. Paths through symbolic links or trailing separators reuse that
  instance, and on macOS `/var/...` and `/private/var/...` no longer conflict.
  When starting from off, status reports `starting` as soon as `start` is
  called, before the queued start runs.
  A path that cannot be created fails with the `FileSystemException` and restores
  status to `off` if no native handles remain.
* Route `Tor.hello` through the injectable native layer so test instances
  can substitute the greeting without calling the real library.
* Drop the unused `tor-config` dependency.
* Skip hidden files such as `.DS_Store` in the native source fingerprint and
  hash sources as bytes, so stray files no longer fail or invalidate builds.
* Avoid hashing all Rust inputs during source builds; full fingerprints remain
  required when selecting prebuilts.
* `rust/build.rs` declares its rerun triggers explicitly and includes
  `ANDROID_NDK_HOME` and `CC_x86_64_linux_android`, so an x86_64 Android
  build picks up a switched NDK without a clean build.
* Validate packaged macOS framework loading and audit Rust dependencies in CI
  without granting write access to the workflow token.
* Keep Cargo's default release stripping on every platform. On macOS it
  retains every exported `tor_*` symbol, and the packaged app starts Tor.

## 0.1.0

* Build the Rust core with Flutter native assets instead of cargokit.
  Requires Flutter 3.47.2 or later, `rustup` on the build machine, and
  NDK 27 or later for Android.
* Remove `NotSupportedPlatform`; `Tor.throwRustException` no longer takes
  a bindings argument.
* Fix `Tor.start` never detecting a failed `tor_start`.

## 0.0.1

* TODO: Describe initial release.
