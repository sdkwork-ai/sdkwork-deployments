# Application Update Standard

This page is the normative standard Deploy applies when it publishes an
application update for any platform and architecture. It defines the data model,
the vendor update protocols Deploy emits, the channel and rollout semantics, and
the backend and public API surfaces. The implementation lives in
`crates/sdkwork-deploy-contract/src/update_targets.rs`,
`crates/sdkwork-intelligence-deploy-service/src/update_targets.rs`, and
`crates/sdkwork-routes-deploy-backend-api/src/update_targets_routes.rs`.

## 1. Scope and ownership

| Concern | Owner |
| --- | --- |
| Update target ledger, channel policy, release records | Deploy (`deploy_app_update_*`) |
| Artifact bytes, digests | Deploy release domain (`deploy_artifact`) or an external CDN |
| Emitting a vendor manifest (`latest.yml`, `appcast.xml`, `updates.json`, …) | Deploy (`provider = deployments`) |
| Applying a manifest on the device | The client application |
| Mobile store review, staged rollout on stores | The store; Deploy records the facts |

Deploy never installs an update on a device. It publishes the facts a device
needs and the manifest its update channel requires, so a client releases an
update by publishing facts rather than by editing a file by hand.

## 2. Update targets

An **update target** is one `(application, platform, architecture)` triple. It is
the unit an operator maintains and the unit a client resolves. A target carries
the installer, the update policy and the channel state; two targets of one
application never share a manifest.

### 2.1 Platform identifiers

The platform set is closed. A client that reports any other value is rejected
with a validation problem rather than silently falling back.

| Platform | Wire id | Delivery standards Deploy emits |
| --- | --- | --- |
| Windows | `windows` | `electron-updater`, `nsis`, `msi` |
| macOS | `macos` | `electron-updater`, `sparkle` |
| Linux | `linux` | `electron-updater`, `appimage-update`, `deb-apt`, `rpm-yum`, `flatpak` |
| Android | `android` | `play-store`, `apk-direct`, `huawei-appgallery` |
| iOS | `ios` | `app-store`, `testflight`, `app-store-managed` |
| HarmonyOS | `harmonyos` | `appgallery`, `hap-direct` |
| Docker | `docker` | `oci-registry` |
| Helm | `helm` | `helm-repository` |
| Generic | `generic` | `rfc6902-latest`, `oci-registry` |

The standard column is exactly `update_standards_for(platform, delivery_kind)` in
`crates/sdkwork-deploy-contract/src/update_targets.rs`: a pairing not listed there
is refused at write time, so an operator cannot publish a protocol the platform
cannot carry. Every standard in the closed vocabulary is reachable from at least
one pairing — a test enforces that, because a standard no pairing offers is dead
vocabulary the console could never select.

Adding a *value* to a closed vocabulary (a new platform, channel or standard) is
additive and does not bump the document `schemaVersion`: a client never
interprets `updateStandard`, so an unknown value is inert rather than misread.
Changing what an existing value *means* is the breaking case and requires the bump.

### 2.2 Architecture identifiers

| Architecture | Meaning |
| --- | --- |
| `x64` | Intel/AMD 64-bit, Apple x86_64, standard CI runners |
| `arm64` | ARM 64-bit (AARCH64), Apple Silicon, ARM servers |
| `x86` | 32-bit x86, only for legacy Windows/Linux desktop builds |
| `universal` | One installer that runs on every architecture of its platform |

Apple `universal2` binaries, Windows `arm64ec`/`x64` emulation, and Android
`arm64-v8a`/`armeabi-v7a`/`x86_64` are all expressed through these four values
plus the artifact `arch` fact in the published manifest; Deploy does not invent
new architecture vocabulary.

### 2.3 Delivery kinds

| Delivery kind | Platform families | Meaning |
| --- | --- | --- |
| `installer` | Windows, macOS, Linux | A downloadable package the client installs itself |
| `store` | Android, iOS, HarmonyOS | The store performs the update; Deploy publishes store metadata |
| `in_app` | Any | The application applies the update itself from a manifest |
| `container_image` | Docker, Helm | Tag-based or digest-based image update |
| `remote_config` | Any | Only configuration or assets update; no binary change |
| `unclassified` | Any | Facts recorded before a delivery kind is chosen; never published |

### 2.4 Mandatory platforms

`windows`, `macos`, `android`, `ios`, and `harmonyos` are mandatory platforms.
An application that publishes updates must keep at least one target on each
mandatory platform it actually ships unless the platform row is marked
`supported = false`. Removing the last supported target of a mandatory platform
is rejected, so an application can never silently stop updating a shipped
platform.

### 2.5 Coming-soon platforms

A platform an application intends to ship but has not built yet is recorded as a
**coming-soon** target: `comingSoon = true` with an optional
`comingSoonNote` (≤160 characters) that an operator authors, for example
"Desktop build — expected in Q1 2027".

The state is both presentation and delivery policy:

- The target stays in the ledger and stays visible on the public download page
  with its note, so a planned platform is announced instead of silently missing
  or offering a dead link.
- The service forces `enabled = false` and `provider = none` on write; a
  console that only toggles the flag can never leave a live feed behind it.
- Publishing, rolling back and changing the rollout are refused while the flag
  is set, and the public feed/download endpoints answer "announced but not
  released yet" instead of serving a manifest.
- `supported` is unchanged: a coming-soon platform is still shipped by the
  application, so it counts toward mandatory-platform coverage.
- Clearing the flag does not publish anything; the operator restores the
  provider and publishes when the build exists.

The public document carries `comingSoon` and `comingSoonNote`, so the download
page renders a disabled "coming soon" entry rather than a download action.

## 3. Update channels

A channel is a named release stream. The identifiers are closed:

| Channel | Audience | Typical source |
| --- | --- | --- |
| `internal` | Automated qualification builds | CI |
| `nightly` | Opted-in users | Nightly CI |
| `beta` | Early adopters | Release candidate |
| `stable` | Every user | Production release |
| `ltc` | Long-term support customers | Security-only backports |

Ordering is `internal < nightly < beta < stable < ltc`. Channels are
independent: publishing `beta` never moves a `stable` client, and a client on a
channel never receives a release published to a lower channel.

`allowed_channels` lists the channels a target's clients may switch to. The
selected channel must be a member, or the write is rejected.

## 4. Version semantics

Every version is a semantic version. Comparison follows semver precedence, so a
prerelease (`1.4.0-beta.3`) sorts below its release (`1.4.0`). Deploy stores
versions as strings and compares them with the same library the clients use, so a
manifest and a device never disagree about which version is newer.

Rules enforced on publish:

- A release's version must be greater than the target channel's current version,
  unless the operator explicitly publishes a rollback.
- `minimum_supported_version` of a published release is recorded per release, so
  a version published this year does not retroactively become mandatory when the
  operator raises the floor for a newer release. Clients read the floor of the
  release they are checking, not the target's current setting.
- A rollback republishes an earlier version with the rollback flag set; clients
  accept it only when `allow_downgrade = true`.

## 5. Staged rollout

`rollout_percentage` is the share of installations that may adopt a release
automatically. The bucket is deterministic and identical on both sides of the
wire:

```
bucket = sha256(product_key + "\0" + version + "\0" + install_id)[0] % 100
included = bucket < rollout_percentage
```

`install_id` is a random identifier the client generates once per installation.
Because the version participates in the hash, widening a rollout keeps every
installation already included, and a new version restarts the distribution.
A manual check bypasses the percentage so an operator can verify a staged
release on a device outside the bucket; an automatic check honors it.

## 6. Rollout control and mandatory updates

| Field | Meaning |
| --- | --- |
| `rollout_percentage` | Share of installations that may adopt automatically (0–100) |
| `check_interval_minutes` | Automatic check period the client adopts (15–1440) |
| `rollout_state` | `active`, `paused`, or `halted` |
| `minimum_supported_version` | Floor below which a client must update before continuing |
| `force_update` | A client below the floor must update before continuing |
| `allow_prerelease` | A client may be offered a prerelease of its channel |
| `allow_downgrade` | A client may adopt a lower version (rollback recipients) |
| `require_signature` | Published manifests must carry a verified signature |
| `release_notes_url` | Release notes the client shows in its update prompt |

`paused` stops new automatic checks from offering the release while keeping
already-offered clients working; `halted` additionally tells clients that were
already offered the release to stop adopting it. Both are operator commands, not
new releases, so halting a bad rollout does not consume a version.

## 7. Vendor update protocols

`update_provider` selects who emits the manifest:

| Provider | Behaviour |
| --- | --- |
| `deployments` | Deploy generates the manifest for the target's delivery standard |
| `external` | The operator supplies a manifest URL that Deploy serves verbatim |
| `store` | The store owns updates; Deploy publishes only store metadata |
| `none` | Updates are paused for this target without removing the installer |

### 7.1 Desktop: `electron-updater`

Deploy serves `<channel>.yml` on Windows and Linux and `<channel>-mac.yml` on
macOS, at
`/app/v3/api/downloads/feed/{productKey}/{platform}/{arch}/{channelFile}`.
The document is the electron-updater 6.x schema:

```yaml
version: '1.4.0'
files:
  - url: 'https://cdn.example.com/app/App-1.4.0-win-x64.exe'
    sha512: 'base64-sha512'
    size: 104857600
path: 'https://cdn.example.com/app/App-1.4.0-win-x64.exe'
sha512: 'base64-sha512'
releaseDate: '2026-12-02T08:50:16.272Z'
stagingPercentage: 20
```

`files[].url` is version-specific, which electron-updater requires for a
version-specific manifest. A stable, version-free URL is the modern practice for
browser downloads (`/downloads/artifact/{uuid}`), not for the updater, because a
version-free updater URL makes a cached manifest and a stale binary disagree.

### 7.2 macOS: Sparkle

Deploy serves an RSS 2.0 appcast at
`/app/v3/api/downloads/appcast/{productKey}/{channel}.xml` with the
`sparkle:version`, `sparkle:shortVersionString`, `sparkle:minimumSystemVersion`,
`sparkle:criticalUpdate`, `sparkle:phasedRolloutInterval`, and
`sparkle:channel` elements Sparkle 2 reads. `edSignature` carries the EdDSA
signature of each enclosure when `require_signature = true`.

### 7.3 Linux: AppImage, APT, RPM, Flatpak

`appimage-update` publishes a versioned AppImage plus its `.zsync` file, which a
Zsync-capable AppImage launcher consumes. `deb-apt` and `rpm-yum` publish a
repository index (`Packages`, `repodata/repomd.xml`) whose entries point at the
versioned package. `flatpak` publishes an OSTree summary and a `.flatpakref`.
Deploy records and emits the index; the distribution mechanism is the package
manager's.

### 7.4 Android

`play-store` publishes only the track metadata (`versionCode`, `track`,
`rolloutFraction`) and the store URL; uploading the APK/AAB stays with Google
Play. `apk-direct` publishes an in-app manifest
(`/app/v3/api/downloads/updates/{productKey}/android/{channel}.json`) with
`versionCode`, `versionName`, `apkUrl`, `sha256`, `sizeBytes`, and `mandatory`.
`huawei-appgallery` publishes the AppGallery package metadata.

### 7.5 iOS

`app-store` and `testflight` publish the store identifier, the current
`CFBundleShortVersionString`, the minimum OS version, and the store URL. iOS
never installs outside the App Store except through documented enterprise or
TestFlight routes, so Deploy never serves an iOS binary.

### 7.6 HarmonyOS

`appgallery` publishes the AGC package metadata; `hap-direct` publishes a signed
HA`P` plus its manifest facts, which only a device with the matching signing
profile accepts.

### 7.7 Container images

`oci-registry` publishes the image reference (`repository:tag@sha256:digest`),
so a container client can pin a digest rather than a mutable tag.
`helm-repository` publishes an `index.yaml` entry.

### 7.8 Generic

`rfc6902-latest` publishes a JSON document clients poll; it is the fallback for
frameworks with no first-class protocol and carries the same fields every other
standard carries, so a client never needs a bespoke protocol to read it.

## 8. Release records

Every publish appends a release record to the target's channel:

| Field | Meaning |
| --- | --- |
| `version` | Semantic version published |
| `version_code` | Monotonic integer for platforms that require one (Android `versionCode`, iOS build number) |
| `channel` | Channel the release belongs to |
| `release_notes` | Operator-supplied notes |
| `release_notes_url` | Link the client shows |
| `artifact_url` | Downloadable package the record points at |
| `sha256`, `sha512` | Digests, when the artifact is known |
| `size_bytes` | Package size |
| `manifest_url` | Published manifest Deploy serves or points at |
| `rollout_percentage` | Rollout at publish time |
| `minimum_supported_version` | Floor this release enforces |
| `mandatory` | Whether this release is mandatory |
| `status` | `published`, `superseded`, or `rolled_back` |
| `published_at` | Publication instant |
| `published_by` | Operator |

Publishing a newer version marks the previous release `superseded`. A rollback
marks the rolled-back release `rolled_back` and republishes the target release
with the rollback flag. Release records are append-only; an operator corrects a
mistake by publishing again, never by rewriting history.

## 9. Backend API

All endpoints live under `/backend/v3/api/apps/{appId}/…`, use the `updateTargets`
tag, declare `Idempotency-Key` on every write, and answer SDKWork v3 envelopes.
List endpoints are paginated; catalog-style collections (channels, standards) are
bounded by design and documented as such.

| Method | Path | operationId | Purpose |
| --- | --- | --- | --- |
| `GET` | `/apps/{appId}/update_targets` | `updateTargets.list` | Targets, optionally filtered by platform |
| `GET` | `/apps/{appId}/update_targets/{platform}/{architecture}` | `updateTargets.retrieve` | One target |
| `PUT` | `/apps/{appId}/update_targets/{platform}/{architecture}` | `updateTargets.update` | Create or replace one target |
| `DELETE` | `/apps/{appId}/update_targets/{platform}/{architecture}` | `updateTargets.delete` | Remove one target |
| `GET` | `/apps/{appId}/update_targets/{platform}/{architecture}/releases` | `updateTargets.releases.list` | Release history |
| `POST` | `/apps/{appId}/update_targets/{platform}/{architecture}/releases` | `updateTargets.releases.publish` | Publish a release |
| `POST` | `/apps/{appId}/update_targets/{platform}/{architecture}/releases/{version}/rollback` | `updateTargets.releases.rollback` | Roll back to a version |
| `POST` | `/apps/{appId}/update_targets/{platform}/{architecture}/rollout` | `updateTargets.rollout.update` | Change rollout, pause or halt |
| `GET` | `/apps/{appId}/update_targets/summary` | `updateTargets.summary.retrieve` | Per-platform rollup for the app list |

## 10. Public API

Every endpoint below is **anonymous** (`x-sdkwork-auth-mode: anonymous`,
`x-sdkwork-permission: false`). This is a requirement, not a convenience: an
installed client checks for and downloads updates on its own schedule, long
before any user session exists. Authentication here would make the update
surface unreachable for the only caller it has.

| Method | Path | Consumer |
| --- | --- | --- |
| `GET` | `/app/v3/api/updates/config?product_key=&platform=&architecture=&channel=&current_version=` | Every client resolving its own target |
| `GET` | `/app/v3/api/updates/feed/{productKey}/{platform}/{arch}/{channelFile}` | electron-updater |
| `GET` | `/app/v3/api/updates/download/{productKey}/{platform}/{arch}/{channel}` | Installer or store page (302) |
| `GET` | `/app/v3/api/downloads/config?product_key=&platform=&architecture=` | Catalog-era clients (migration) |
| `GET` | `/app/v3/api/downloads/feed/{productKey}/{platform}/{arch}/{channelFile}` | Catalog-era electron-updater |
| `GET` | `/app/v3/api/downloads/appcast/{productKey}/{channel}.xml` | Sparkle |
| `GET` | `/app/v3/api/downloads/updates/{productKey}/{platform}/{channel}.json` | Mobile and generic in-app clients |
| `GET` | `/app/v3/api/downloads/artifact/{uuid}` | Browser downloads (302) |

Cache policy: the configuration document and the manifest carry
`public, max-age=60, stale-while-revalidate=300` — short enough that an operator
halting a rollout reaches clients quickly. The download redirect is `no-cache`,
because a cached redirect would keep handing a client the version the operator
just withdrew.

The `/downloads/` routes are the catalog-era surface kept for migrations; new
clients use `/updates/`, which is keyed by `(product_key, platform,
architecture)` and carries the delivery standard and rollout state.

The `updates/` surface is mounted by `build_updates_public_router` and listed in
`deploy_app_api_public_path_prefixes()`, which is what exempts it from the
framework's authenticated-prefix check.

## 10.1 Tenant console API

The console maintains the same ledger the platform operator maintains, mounted at
`/app/v3/api/apps/{appId}/update_targets…` with the app-plane context. Both
surfaces mount one `DeployUpdateTargetsApi` service, so the delivery-standard
pairing rule, the mandatory-platform guard and the publish/rollback semantics
cannot diverge between the two callers. Only the authentication surface differs.

## 10.2 Commercial endpoint

BirdCoder's packaged distribution configuration points at
`https://api.birdcoder.com/app/v3/api/updates/config` with product key
`birdcoder-desktop`. Both live in `brands/birdcoder.json`
(`desktop.updateConfigUrl`, `desktop.updateProductKey`) and travel into the
packaged manifest as `dshDesktopDistribution`, so the shipped client resolves
update facts from Deploy without an operator touching a build.

The catalog-era table below is retained for migration reference.

| Method | Path | Consumer |
| --- | --- | --- |
| `GET` | `/app/v3/api/downloads/config?product_key=&platform=&architecture=&channel=` | Desktop and mobile clients resolving their target |
| `GET` | `/app/v3/api/downloads/feed/{productKey}/{platform}/{arch}/{channelFile}` | electron-updater |
| `GET` | `/app/v3/api/downloads/appcast/{productKey}/{channel}.xml` | Sparkle |
| `GET` | `/app/v3/api/downloads/updates/{productKey}/{platform}/{channel}.json` | Mobile and generic in-app clients |
| `GET` | `/app/v3/api/downloads/artifact/{uuid}` | Browser downloads (302 to the current location) |

The configuration document keeps its published `schemaVersion`
(`2026-11-10.sdkwork-download-update-config.v1`) and gains additive fields only;
a client refuses a document whose `schemaVersion` it does not know and falls back
to its packaged manifest. The additional fields are `versionCode`, `downloadUrl`,
`manifestUrl`, `sha256`, `sizeBytes`, `forceUpdate`, `releaseNotes`,
`releaseNotesUrl`, `publishedAt`, `rolloutState`, `deliveryKind`,
`updateStandard`, `supported`.

## 11. Commercial operation

**Production endpoint.** Deploy serves the public surface on its own API origin;
for BirdCoder that origin is `https://api.birdcoder.com`. A client's packaged
distribution configuration names
`https://api.birdcoder.com/app/v3/api/downloads/config` and the hosts it may
follow, so an operator changes rollout and feed facts without shipping a build.

**Long-term standardisation.** The platform, architecture, channel, delivery-kind
and provider vocabularies are closed and versioned with the schema token. A new
platform or protocol is added by extending the closed set and bumping the
document `schemaVersion`, which older clients refuse rather than misread. The
release ledger is append-only, so audits and rollbacks replay against stored
facts rather than reconstructing them.

**Failure isolation.** A target with `provider = none`, `enabled = false`, or an
unsupported platform never blocks another target's clients. A missing manifest is
a per-target condition the client treats as "check failed, retry later", never as
"no updates exist".
