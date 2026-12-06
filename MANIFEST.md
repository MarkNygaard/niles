<!-- DO NOT EDIT BY HAND. Generated from features.toml — run `cargo run -p niles-bin -- generate-manifest`. -->

# niles — feature manifest

Niles is an AI-first home-automation system for private homes. It listens to natural-language voice commands, dispatches them through a tiered intent router, and can escalate to an LLM when a request exceeds the deterministic tier. The feature catalog below tracks every user-observable capability shipped so far. For the crate map, the house rules and the big decisions see ARCHITECTURE.md.

## ambient

| Feature | Summary | Since |
| --- | --- | --- |
| `curve-brightness` | Per-minute adaptive brightness curve based on time of day | [#5](https://github.com/MarkNygaard/niles/pull/5) |
| `curve-color-temp` | Per-minute adaptive color-temperature curve based on time of day | [#7](https://github.com/MarkNygaard/niles/pull/7) |
| `curve-morning-routine` | Gradual morning-routine ramp that respects per-room claims | [#24](https://github.com/MarkNygaard/niles/pull/24) |
| `morning-routine-keeps-manual` | At the end of the morning routine, a light set by hand during the ramp keeps its level instead of going to full | [#466](https://github.com/MarkNygaard/niles/pull/466) |
| `manual-mode-from-tools-and-rules` | A level, warmth, colour or effect set by the model or an automation puts the light in manual mode; on or off does not | [#466](https://github.com/MarkNygaard/niles/pull/466) |
| `manual-mode-override` | Clear manual-mode overrides after a configurable timeout | [#32](https://github.com/MarkNygaard/niles/pull/32) |

## api

| Feature | Summary | Since |
| --- | --- | --- |
| `api-events-approval-changed` | approval_changed on /events/stream when one is held, answered or lapses, to its person only | [#455](https://github.com/MarkNygaard/niles/pull/455) |
| `api-events-notifications` | notification_added and notifications_read on /events/stream, to their person only | [#483](https://github.com/MarkNygaard/niles/pull/483) |
| `api-events-restart` | restart_pending_changed and restart_started on /events/stream, to everyone | [#507](https://github.com/MarkNygaard/niles/pull/507) |
| `api-events-stream` | WebSocket /events/stream pushes real-time device and system events | [#86](https://github.com/MarkNygaard/niles/pull/86) |
| `api-events-update` | update_checked on /events/stream, to everyone | [#516](https://github.com/MarkNygaard/niles/pull/516) |
| `events-artifact-status` | artifact_changed on /events/stream, to its owner and whoever it is shared with only: the status line follows a job | [#429](https://github.com/MarkNygaard/niles/pull/429) |
| `api-artifact-images` | GET /me/artifacts/{id}/images/{image}: a picture an artifact keeps, its owner's only; GET lists them | [#442](https://github.com/MarkNygaard/niles/pull/442) |
| `api-get-devices` | GET /devices returns the full device registry snapshot | [#13](https://github.com/MarkNygaard/niles/pull/13) |
| `api-get-room` | GET /rooms/{room} returns the devices in a single room | [#13](https://github.com/MarkNygaard/niles/pull/13) |
| `api-healthz` | GET /healthz returns a liveness probe for load balancers | [#13](https://github.com/MarkNygaard/niles/pull/13) |
| `api-plugin-log-image` | GET /plugins/{id}/log for a plugin's last lines, and /plugins/{id}/image for its pages' pictures, fetched by Niles | [#391](https://github.com/MarkNygaard/niles/pull/391) |
| `api-plugins` | GET /plugins lists installed plugins with their status and last error | [#388](https://github.com/MarkNygaard/niles/pull/388) |
| `api-plugins-library` | GET /plugins/install/library: the add-on library from the registry's one index.json, kept 6 hours; no GitHub API calls | [#469](https://github.com/MarkNygaard/niles/pull/469) |
| `api-training-today` | GET /me/training/today: the signed-in person's training plan read for today, or plan null without one | [#438](https://github.com/MarkNygaard/niles/pull/438) |
| `api-artifact-pages` | An artifact's page_html and the house's today on GET /me/artifacts/{id}; PATCH remove_page; each version with its page | [#440](https://github.com/MarkNygaard/niles/pull/440) |
| `api-artifact-shares` | GET/PUT/DELETE /me/artifacts/{id}/shares, its owner's only; every artifact route answers by owner, edit or view | [#452](https://github.com/MarkNygaard/niles/pull/452) |
| `api-chat-attachments` | POST /chat takes a multipart body with up to 5 files of 10 MB; GET …/attachments/{a} serves one to its owner | [#449](https://github.com/MarkNygaard/niles/pull/449) |
| `api-chat-pin` | PUT and DELETE /chat/conversations/{id}/pin pin a person's own conversation to the top of GET /chat/conversations | [#553](https://github.com/MarkNygaard/niles/pull/553) |
| `api-chat-rename` | PUT /chat/conversations/{id}/title names a person's own conversation; an empty title brings the automatic one back | [#570](https://github.com/MarkNygaard/niles/pull/570) |
| `api-me-approvals` | GET /me/approvals, POST /me/approvals/{id}, GET /me/approvals/history?before=; the caller's own only | [#455](https://github.com/MarkNygaard/niles/pull/455) |
| `api-me-notifications` | GET /me/notifications?before= (50 a page, with unread) and POST /me/notifications/read; the signed-in person's own only | [#483](https://github.com/MarkNygaard/niles/pull/483) |
| `api-plugins-manage` | POST /plugins/install/preview and /plugins/install; update, rollback, enable, disable and DELETE per plugin | [#390](https://github.com/MarkNygaard/niles/pull/390) |
| `api-post-device` | POST /rooms/{room}/{device} sets one light, in whichever source it comes from | [#59](https://github.com/MarkNygaard/niles/pull/59) |
| `api-post-lights` | POST /lights sets every light in the house in one request | [#189](https://github.com/MarkNygaard/niles/pull/189) |
| `api-post-room` | POST /rooms/{room} sets every light in a room in one request | [#178](https://github.com/MarkNygaard/niles/pull/178) |
| `api-push` | GET /push/key; GET, POST and DELETE /me/push for this person's devices; POST /me/push/test | [#432](https://github.com/MarkNygaard/niles/pull/432) |
| `api-system-restart` | GET /system/restart says what waits, the boot id, the build and what a restart cuts short; POST restarts Niles | [#507](https://github.com/MarkNygaard/niles/pull/507) |
| `api-system-update` | GET /system/update says which build runs and what is newest without waiting; POST /system/update/check checks now | [#516](https://github.com/MarkNygaard/niles/pull/516) |
| `api-web-search-test` | POST /integrations/web_search/test runs a web and an image query through the saved SearXNG and counts the results | [#451](https://github.com/MarkNygaard/niles/pull/451) |

## automations

| Feature | Summary | Since |
| --- | --- | --- |
| `automations-any-device-action` | Any device that reports an action, such as a printer finishing, can start a rule, and the editor offers it | [#393](https://github.com/MarkNygaard/niles/pull/393) |
| `automations-motion-groups` | A motion trigger or condition over several sensors or rooms: no motion in any of them for 2 minutes, or motion in one | [#450](https://github.com/MarkNygaard/niles/pull/450) |
| `automations-rule-in-full` | A rule said a line at a time from the rule itself, shown with Save in the chat and used for the confirmation | [#450](https://github.com/MarkNygaard/niles/pull/450) |
| `automations-save-warnings` | Saving or proposing a rule warns when a check after a wait could end it with nothing to try again | [#450](https://github.com/MarkNygaard/niles/pull/450) |

### `automations-motion-groups` — example phrasings

- keep the hallway and kitchen lights on while I move between them
- turn both off once neither room has had motion for two minutes

## llm

| Feature | Summary | Since |
| --- | --- | --- |
| `browsing-authenticator-codes` | A saved login can keep its authenticator key, and Niles types the sign-in code itself | [#528](https://github.com/MarkNygaard/niles/pull/528) |
| `browsing-popups-and-choices` | Niles closes cookie and newsletter popups itself and picks a size or colour with no card; the live view can be enlarged | [#539](https://github.com/MarkNygaard/niles/pull/539) |
| `browsing-sign-in` | Niles signs in with a saved login only on its own sites, asks for a sign-in code on a card, and stops at a CAPTCHA | [#526](https://github.com/MarkNygaard/niles/pull/526) |
| `tool-browsing` | Do something on a website from the chat: Niles reads the pages, and each click, typing or submit waits on a card | [#520](https://github.com/MarkNygaard/niles/pull/520) |
| `tool-command-history` | Ask what was said to Niles and when, from 14 days of spoken turns kept in Postgres | [#508](https://github.com/MarkNygaard/niles/pull/508) |
| `tool-datetime` | Return the current date and time in the configured timezone | [#84](https://github.com/MarkNygaard/niles/pull/84) |
| `tool-device-history` | Ask how devices were at a past time and set them back, from 14 days of history in Postgres | [#508](https://github.com/MarkNygaard/niles/pull/508) |
| `tool-explain-device-state` | Provide a natural-language explanation of a device's current state | [#70](https://github.com/MarkNygaard/niles/pull/70) |
| `tool-light-control` | Turn lights on or off and set brightness or color temperature | [#3](https://github.com/MarkNygaard/niles/pull/3) |
| `tool-look-up-capability` | Retrieve a capability reference document by name for the LLM context | [#84](https://github.com/MarkNygaard/niles/pull/84) |
| `tool-scene-control` | Apply a saved scene however it was asked for, through the model's apply_scene tool | [#517](https://github.com/MarkNygaard/niles/pull/517) |
| `tool-set-timer` | The model sets a timer the fixed phrasing missed, ringing on the satellite it was asked at | [#545](https://github.com/MarkNygaard/niles/pull/545) |
| `tool-sonos-transport` | Control Sonos speaker transport state via the speakers subsystem | [#65](https://github.com/MarkNygaard/niles/pull/65) |
| `tool-timer` | Set, cancel, and list timers via structured tool calls | [#3](https://github.com/MarkNygaard/niles/pull/3) |
| `tool-tv-volume` | tv_volume sets, steps, mutes or unmutes the TV's own speakers; music_volume turns the TV in a room with no Sonos | [#403](https://github.com/MarkNygaard/niles/pull/403) |
| `tool-weather` | Fetch current weather and forecast via Open-Meteo | [#81](https://github.com/MarkNygaard/niles/pull/81) |
| `tool-web-search` | Search the web via SearXNG and return summarized results; offered while the SearXNG add-on is set up | [#83](https://github.com/MarkNygaard/niles/pull/83) |

### `tool-browsing` — example phrasings

- put a 2 m USB-C cable in my basket on shop.example
- book a delivery time on shop.example

### `tool-command-history` — example phrasings

- what did I ask you this morning
- turn it off again

### `tool-device-history` — example phrasings

- set the lights like yesterday at eight
- make it like last night
- when did the kitchen light go off

### `tool-scene-control` — example phrasings

- turn on the movie scene
- movie time, please

### `tool-set-timer` — example phrasings

- set a timer for ten minutes, yeah, start the setting

## runtime

| Feature | Summary | Since |
| --- | --- | --- |
| `approval-log` | Every approval logged when asked and answered, lapses included; one summary line, never the arguments | [#455](https://github.com/MarkNygaard/niles/pull/455) |
| `browsing-order-card` | Placing an order waits on its own card with the page's total and delivery address; card details stop the run | [#527](https://github.com/MarkNygaard/niles/pull/527) |
| `notify-approval-waiting` | Something waiting for your yes is on your page at once, on your devices at once or a minute later; a tap opens its card | [#483](https://github.com/MarkNygaard/niles/pull/483) |
| `push-approval-buttons` | On Android and computers an approval's notification has Deny, Approve where a spoken yes counts, Review for a mail | [#485](https://github.com/MarkNygaard/niles/pull/485) |
| `push-approval-replaced` | Answered or lapsed, an approval's notification is replaced quietly on your other devices with what became of it | [#485](https://github.com/MarkNygaard/niles/pull/485) |
| `schedule-acts-on-a-login` | A schedule can be allowed to sign in, click and submit on one saved login's sites with no card; typing and paying ask | [#544](https://github.com/MarkNygaard/niles/pull/544) |
| `artifacts-designed-pages` | A new trip or training plan comes with a page the assistant designs as it writes it; the built-in view is a fallback | [#506](https://github.com/MarkNygaard/niles/pull/506) |
| `artifacts-documents` | Claude or ChatGPT saves documents for you, with versions, and writes a big one in the background | [#429](https://github.com/MarkNygaard/niles/pull/429) |
| `artifacts-edits` | Changes made in the chat as edits, a page edited in place however big; big content changes finish in the background | [#474](https://github.com/MarkNygaard/niles/pull/474) |
| `artifacts-pages` | Ask Claude or ChatGPT for a page for any saved artifact: HTML that draws its data, and draws again as the data changes | [#440](https://github.com/MarkNygaard/niles/pull/440) |
| `artifacts-pictures` | Pictures in a document, a trip or a page, found with the house's search and kept as Niles's own clean copies | [#442](https://github.com/MarkNygaard/niles/pull/442) |
| `artifacts-sharing` | Share a saved artifact with someone in the house, to read or to edit; an editor's own Claude or ChatGPT can change it | [#452](https://github.com/MarkNygaard/niles/pull/452) |
| `artifacts-trip` | A trip planned in the background: days, places, stays and bookings, a countdown, and a packing list to tick | [#434](https://github.com/MarkNygaard/niles/pull/434) |
| `assistant-built-in-search` | Without SearXNG, Claude searches with Claude Code's own WebSearch (never WebFetch); ChatGPT is told it has no search | [#451](https://github.com/MarkNygaard/niles/pull/451) |
| `assistant-none` | Choose Niles's own model as the assistant: neither Claude nor ChatGPT answers, and nothing runs in the background | [#394](https://github.com/MarkNygaard/niles/pull/394) |
| `assistant-reads-attachments` | Claude or ChatGPT answers about an attached photo or PDF; a message with files always goes to the assistant | [#449](https://github.com/MarkNygaard/niles/pull/449) |
| `web-search-live` | Adding, changing or removing the SearXNG address takes hold with the next search, without a restart | [#451](https://github.com/MarkNygaard/niles/pull/451) |
| `runtime-build-info` | A workflow-built image knows its commit and build date and logs them at start; any other build is a dev build | [#516](https://github.com/MarkNygaard/niles/pull/516) |
| `runtime-orderly-stop` | A restart, SIGTERM or Ctrl-C stops Niles in order: requests finish, delays are kept, satellites and MQTT close, exit 0 | [#507](https://github.com/MarkNygaard/niles/pull/507) |
| `runtime-update-check` | Every six hours and when About Niles opens, Niles asks GitHub anonymously for a newer image; offline it says so | [#516](https://github.com/MarkNygaard/niles/pull/516) |
| `ui-reload-on-new-build` | An open app, the iPhone Home Screen one included, reloads itself once when Niles comes back as another build | [#516](https://github.com/MarkNygaard/niles/pull/516) |
| `notification-history` | What Niles says unprompted is kept in Postgres, so "what did I miss" still knows after a restart | [#466](https://github.com/MarkNygaard/niles/pull/466) |
| `notifications-for-the-house` | An announcement with no room is spoken in every room with a satellite, still under quiet hours | [#466](https://github.com/MarkNygaard/niles/pull/466) |
| `notifications-kept` | Every notification to a person kept, pushed or not: the newest 200, a newer one about the same thing replacing the last | [#483](https://github.com/MarkNygaard/niles/pull/483) |
| `push-artifact-ready` | A notification on your phone or computer when a document written in the background is ready; a tap opens it | [#432](https://github.com/MarkNygaard/niles/pull/432) |
| `push-artifact-shared` | A notification when someone shares an artifact with you, from the app or by asking: Mark shared “Thailand trip” with you | [#452](https://github.com/MarkNygaard/niles/pull/452) |
| `observability-command-log` | Every spoken turn kept in Postgres for 14 days, on whenever there is a database | [#508](https://github.com/MarkNygaard/niles/pull/508) |
| `observability-state-log` | Each device's whole state after every change kept in Postgres for 14 days, on with a database | [#508](https://github.com/MarkNygaard/niles/pull/508) |
| `persistence-json-store` | JSON file persistence for timers, scenes, and morning-routine claims | [#64](https://github.com/MarkNygaard/niles/pull/64) |
| `plugins-check-listing` | `niles plugin check` lists a plugin's permissions; `--listing` also checks the marker the add-on library needs | [#469](https://github.com/MarkNygaard/niles/pull/469) |
| `plugins-dev-check` | `niles plugin check` validates a plugin as an install would; `niles plugin dev` runs one against a stand-in house | [#388](https://github.com/MarkNygaard/niles/pull/388) |
| `plugins-dev-loopback-wait` | `niles plugin dev` waits for MQTT before --call, runs the newer build, and reaches a fake device with --allow-loopback | [#393](https://github.com/MarkNygaard/niles/pull/393) |
| `plugins-disable-remove` | Turn a plugin off and keep its data, or remove it with its devices, storage, settings and secrets | [#390](https://github.com/MarkNygaard/niles/pull/390) |
| `plugins-install` | Install a plugin from a GitHub release after a preview of its permissions; exactly the previewed files run | [#390](https://github.com/MarkNygaard/niles/pull/390) |
| `plugins-install-count` | A fresh install downloads the release's niles-installed once per house, so GitHub counts installs; previews don't | [#469](https://github.com/MarkNygaard/niles/pull/469) |
| `plugins-interface-versions` | Plugins built for interface 0.1 keep running beside 0.2 ones, marked as built for an older Niles | [#392](https://github.com/MarkNygaard/niles/pull/392) |
| `plugins-mqtt` | Plugins on interface 0.2 talk MQTT to the brokers their manifest names; Niles holds the connection and reconnects | [#392](https://github.com/MarkNygaard/niles/pull/392) |
| `plugins-mqtt-trust-device` | A device's own MQTT certificate is trusted on first use and pinned; a changed one waits for the household to accept it | [#392](https://github.com/MarkNygaard/niles/pull/392) |
| `plugins-notification-outcomes` | Room-only add-on announcements with validated audiences and tracked transport, partial, suppressed and failed outcomes | [#484](https://github.com/MarkNygaard/niles/pull/484) |
| `plugins-plain-errors` | Plugins' MQTT and HTTP failures read as plain reasons, such as connection refused or wrong username or password | [#393](https://github.com/MarkNygaard/niles/pull/393) |
| `plugins-room-light` | A plugin can keep a light out of its room's lights, so room commands, scenes, presence and the curve leave it alone | [#393](https://github.com/MarkNygaard/niles/pull/393) |
| `plugins-runtime` | Run third-party integrations as sandboxed WebAssembly components; their devices, tools and pages join the house | [#388](https://github.com/MarkNygaard/niles/pull/388) |
| `plugins-several-in-one-repo` | Several add-ons in one repo: owner/repo/<id> installs and updates from tags <id>-vX.Y.Z; Browse lists each | [#491](https://github.com/MarkNygaard/niles/pull/491) |
| `plugins-speech-stream` | Permission-gated room speech sessions with explicit enablement, bounded work, expiry and asynchronous outcomes | [#482](https://github.com/MarkNygaard/niles/pull/482) |
| `plugins-time-zone` | Plugins on interface 0.2.1 are told the house's time zone; 0.2.0 plugins run unchanged | [#393](https://github.com/MarkNygaard/niles/pull/393) |
| `plugins-update-rollback` | Plugins are checked for newer releases; an update shows the permission change and rolls back if it soon fails | [#390](https://github.com/MarkNygaard/niles/pull/390) |
| `plugins-websocket` | Add-ons connect to permission-scoped WebSocket endpoints through the host, with bounded queues and reconnect callbacks | [#470](https://github.com/MarkNygaard/niles/pull/470) |
| `providers-default-elevenlabs-cerebras` | A new install hears with ElevenLabs and thinks with Cerebras; stored Groq settings fall back to them and say so | [#394](https://github.com/MarkNygaard/niles/pull/394) |
| `artifacts-training-plan` | A training plan toward a race, made from your own Strava runs: weeks, a countdown and today's session under Saved | [#430](https://github.com/MarkNygaard/niles/pull/430) |
| `notify-workout-counted` | A notification once per workout counted on your plan: Your 8.2 km run on Saturday was counted as the long run | [#483](https://github.com/MarkNygaard/niles/pull/483) |
| `training-plan-follows-runs` | A training plan follows your Strava runs: each marks its session done, and Claude or ChatGPT adjusts what is to come | [#436](https://github.com/MarkNygaard/niles/pull/436) |
| `training-strava-sync` | Each person's own Strava: 180 days on connect, then a poll every 15 minutes within Strava's rate limits | [#418](https://github.com/MarkNygaard/niles/pull/418) |

### `schedule-acts-on-a-login` — example phrasings

- every Monday at midnight, book Tuesday's yoga class on my gym login

### `artifacts-designed-pages` — example phrasings

- plan our trip to Thailand in January
- make me a training plan for the Copenhagen Half

### `artifacts-documents` — example phrasings

- write a packing list for the cabin
- make a travel plan for our Thailand trip
- add sunscreen to my packing list

### `artifacts-edits` — example phrasings

- make the headings on the Thailand page green
- put the image to the right of the heading
- move the ferry to Koh Tao to 9:30
- make our trip a week longer

### `artifacts-pages` — example phrasings

- make my trip plan look nicer
- make a page for my training plan
- make the packing list into a poster

### `artifacts-pictures` — example phrasings

- add some pictures to my trip
- put a photo of the beach on day three
- make a page for our trip with pictures of each place

### `artifacts-sharing` — example phrasings

- share the Thailand trip with Majse so she can edit it
- let Majse see my training plan
- add Chiang Mai to our Thailand trip
- stop sharing the packing list with Majse

### `artifacts-trip` — example phrasings

- plan our trip to Thailand from 3 to 23 January
- make an itinerary for two weeks in Japan
- add a day in Chiang Mai to our Thailand trip

### `assistant-built-in-search` — example phrasings

- what's the news today
- when does the ferry to Samsø leave

### `assistant-reads-attachments` — example phrasings

- what's this plant
- add what's on this receipt to the shopping list

### `artifacts-training-plan` — example phrasings

- make me a half marathon training plan
- plan my training for the Copenhagen Half on 13 December
- move my long run to Saturday

## ui

| Feature | Summary | Since |
| --- | --- | --- |
| `auth-api-key-made` | Niles makes its own API key on a start with a database, and a new one works at once with no restart | [#405](https://github.com/MarkNygaard/niles/pull/405) |
| `auth-api-token` | A bearer token for reading the API from a terminal | [#186](https://github.com/MarkNygaard/niles/pull/186) |
| `auth-github-sign-in` | Sign in with GitHub, against an allowlist of verified email addresses | [#186](https://github.com/MarkNygaard/niles/pull/186) |
| `browsing-in-the-chat` | While Niles browses, the reply being waited for shows the page live; a site that refuses automated browsers is said so | [#537](https://github.com/MarkNygaard/niles/pull/537) |
| `browsing-live-view` | Watch Niles's browser live in the Niles panel, take it over and give it back; Niles hands it over on a CAPTCHA | [#534](https://github.com/MarkNygaard/niles/pull/534) |
| `chat-attachments` | Attach photos and PDFs to a chat message by dragging, the paperclip or a paste; chips before sending, thumbnails after | [#449](https://github.com/MarkNygaard/niles/pull/449) |
| `chat-stop` | A Stop button while Niles answers in the chat: the answer is dropped and the message goes back in the box | [#565](https://github.com/MarkNygaard/niles/pull/565) |
| `ui-approval-link` | #/chat?approval= and an approval's id opens its card in the conversation, outlined, or in Approvals when it has none | [#485](https://github.com/MarkNygaard/niles/pull/485) |
| `ui-approvals-history` | Approvals history in the panel and on My profile: each decided or lapsed, "Allowed once · 15:34", Show older | [#455](https://github.com/MarkNygaard/niles/pull/455) |
| `ui-approvals-panel` | Approvals tab in Niles's panel: what needs review, folded with Details, answered there; a count on the tab | [#455](https://github.com/MarkNygaard/niles/pull/455) |
| `ui-artifact-page-frame` | An artifact's page in a sealed frame, no network and no Niles: a Page / Built-in switch, links opened on a yes | [#440](https://github.com/MarkNygaard/niles/pull/440) |
| `ui-artifact-pictures` | Pictures drawn from Niles's own copies with their credit; a picture by its web address is never fetched | [#442](https://github.com/MarkNygaard/niles/pull/442) |
| `ui-artifact-share-menu` | A share menu on an open artifact: Share, Copy, Word for documents, plans and trips, Markdown, a podcast's MP3 | [#472](https://github.com/MarkNygaard/niles/pull/472) |
| `ui-artifact-sharing` | Share from an open artifact: None, View or Edit for each person; Saved marks what is shared and who changed it last | [#452](https://github.com/MarkNygaard/niles/pull/452) |
| `ui-chat-pin-conversation` | Pin a conversation in the Niles panel and it stays on top under Pinned, kept however many new ones start | [#553](https://github.com/MarkNygaard/niles/pull/553) |
| `ui-chat-rename-conversation` | Rename a conversation in the Niles panel; the name outlasts new turns, and clearing it brings the automatic one back | [#570](https://github.com/MarkNygaard/niles/pull/570) |
| `ui-push-nudge` | While a document is being written, one tap on "Notify me when it's done" turns notifications on for this device | [#432](https://github.com/MarkNygaard/niles/pull/432) |
| `ui-saved-artifacts` | Saved tab: pin, archive, rename, tick checklists, restore versions; a card with a preview under the reply | [#429](https://github.com/MarkNygaard/niles/pull/429) |
| `ui-training-plan-sessions` | Tap a training plan's session to mark it done or skipped, and read the coach's notes on the plan | [#436](https://github.com/MarkNygaard/niles/pull/436) |
| `linear-webhook` | Linear's card takes a webhook signing secret; once saved, an issue going to review or done is announced | [#466](https://github.com/MarkNygaard/niles/pull/466) |
| `plugins-library` | Browse lists add-ons others published, Listed before Unreviewed, with installs and stars; Install opens the same preview | [#469](https://github.com/MarkNygaard/niles/pull/469) |
| `plugins-widget-room-setting` | A plugin's widget can start in the room one of its settings names, and moves when the setting changes | [#393](https://github.com/MarkNygaard/niles/pull/393) |
| `ui-media-without-sonos` | Media without Sonos: the TV's switch, what is on and its own volume; no Sonos-only cards; with no TV, where to add one | [#408](https://github.com/MarkNygaard/niles/pull/408) |
| `ui-plugin-pages` | Plugins' pages join the menu and their widgets the front page and rooms, drawn from their declared trees | [#391](https://github.com/MarkNygaard/niles/pull/391) |
| `ui-plugin-setup` | A plugin's panel: a setup form generated from its manifest's settings, its log, and where its widgets go | [#391](https://github.com/MarkNygaard/niles/pull/391) |
| `ui-plugins` | Add-ons page: add-on from GitHub, and a panel per plugin to turn it off, update, roll back or remove it | [#390](https://github.com/MarkNygaard/niles/pull/390) |
| `ui-tv-volume` | The TV row has volume down and up, a slider and mute while it is on, where the TV is the speaker; POST /tv/volume | [#403](https://github.com/MarkNygaard/niles/pull/403) |
| `ui-tv-wake-mac` | TV panel: the wake MAC, detected or set by hand and kept through pairing; power-on says when the TV did not answer | [#409](https://github.com/MarkNygaard/niles/pull/409) |
| `ui-web-search-addon` | Web search (SearXNG) as an add-on: its address saved in the app, its status, a Test of web and image search, Remove | [#451](https://github.com/MarkNygaard/niles/pull/451) |
| `ui-installable` | Install the dashboard to a phone's Home Screen as an app | [#179](https://github.com/MarkNygaard/niles/pull/179) |
| `ui-room-card-blinds` | A room card with lights and blinds has separate Lights and Blinds buttons beside Heating, each opening its own sheet | [#404](https://github.com/MarkNygaard/niles/pull/404) |
| `ui-room-card-heating-now` | A room card's flame is filled while tado says that room's radiator is heating | [#556](https://github.com/MarkNygaard/niles/pull/556) |
| `ui-room-dashboard` | Web dashboard of every room, switching a whole room or one light | [#178](https://github.com/MarkNygaard/niles/pull/178) |
| `ui-room-hidden` | Hide a room from the dashboard's grid in Settings → Rooms; voice, rules, the API and the house's counts still reach it | [#404](https://github.com/MarkNygaard/niles/pull/404) |
| `ui-notifications-bell` | The bell counts what is unread, 9+ over nine, live; opening the page reads what is on it, and every bell of yours clears | [#483](https://github.com/MarkNygaard/niles/pull/483) |
| `ui-notifications-page` | Notifications, by the avatar: Now (today's run, a delivery, pair this phone), then all Niles told you; Home is the house | [#483](https://github.com/MarkNygaard/niles/pull/483) |
| `ui-todays-run-card` | Today's run under Now on your Notifications page: the session, the next, the week's km, the coach's note, Done, Skipped | [#438](https://github.com/MarkNygaard/niles/pull/438) |
| `config-live-speaking-integrations` | Speaking and integration settings say they apply at once, as they always did, and the voice lock asks for no restart | [#507](https://github.com/MarkNygaard/niles/pull/507) |
| `my-mcp-servers` | My profile → MCP servers: a person's own MCP servers, by key or sign-in, whose tools only they get in the written chat | [#530](https://github.com/MarkNygaard/niles/pull/530) |
| `my-schedules` | My profile → Schedules: a person's own tasks the assistant answers on time as them, into a new conversation | [#532](https://github.com/MarkNygaard/niles/pull/532) |
| `ui-about-niles` | About Niles in Settings: version, commit and build date; Update available lists what's new and how to update | [#516](https://github.com/MarkNygaard/niles/pull/516) |
| `ui-api-access` | Settings → API access: the key masked, with reveal, copy, a curl example and New key, for a signed-in person only | [#405](https://github.com/MarkNygaard/niles/pull/405) |
| `ui-own-menu` | Your own menu in Settings → Menu, in place of everyone's, with saved items added from their share menu | [#562](https://github.com/MarkNygaard/niles/pull/562) |
| `ui-profile-sections` | My profile laid out like Settings: About you, My phone, Notifications, each add-on a page, Approvals | [#455](https://github.com/MarkNygaard/niles/pull/455) |
| `ui-push-notifications` | My profile → Notifications: on for this device, your devices, Send a test; iPhone asks for the Home Screen app | [#432](https://github.com/MarkNygaard/niles/pull/432) |
| `ui-restart-now` | Restart now under Kubernetes or a declared supervisor: says what a restart cuts short, waits for the new Niles, reloads | [#507](https://github.com/MarkNygaard/niles/pull/507) |
| `ui-restart-pending` | While a change waits for a restart, the top of Settings names it and its menu has a dot; changing it back clears both | [#507](https://github.com/MarkNygaard/niles/pull/507) |
| `ui-saved-logins` | My profile → Vault: a site's login for browsing, added there or from the chat; the password is never shown again | [#521](https://github.com/MarkNygaard/niles/pull/521) |
| `ui-settings-system` | Settings splits the system (Devices: the broker; Voice & AI: hearing, thinking, speaking) from optional add-ons | [#394](https://github.com/MarkNygaard/niles/pull/394) |
| `ui-setup-checklist` | On a new install each System page leads with what it still needs, and the settings list counts it | [#394](https://github.com/MarkNygaard/niles/pull/394) |
| `ui-strava-connect` | My profile → Strava: set up your own Strava app, save its keys, connect, last sync, Sync now, disconnect | [#418](https://github.com/MarkNygaard/niles/pull/418) |
| `ui-update-dot` | While a newer Niles is published, Settings and its About Niles entry carry a dot | [#516](https://github.com/MarkNygaard/niles/pull/516) |
| `ui-voice-roles` | Picking a hearing or thinking provider sets it up: its API key sits beside it, and one save declares it | [#394](https://github.com/MarkNygaard/niles/pull/394) |
| `vault-activity` | Vault shows what each saved login was used for: sign-ins, codes and changes, with the site and the conversation | [#528](https://github.com/MarkNygaard/niles/pull/528) |
| `vault-redesign` | Vault lists logins with site icons beside each one's detail and activity by day; authenticator QR codes scan in | [#541](https://github.com/MarkNygaard/niles/pull/541) |

### `my-mcp-servers` — example phrasings

- find my notes on the trip in Notion
- what's assigned to me in Linear?

### `my-schedules` — example phrasings

- every Monday at 8, give me my open Linear issues by priority
- each weekday at 7, what's in my calendar today

## voice

| Feature | Summary | Since |
| --- | --- | --- |
| `tier-two-escalation` | Escalate a voice request to the Tier 2 LLM when Tier 0/1 cannot answer | [#87](https://github.com/MarkNygaard/niles/pull/87) |
| `voice-acts-when-sure` | By voice, the model acts when it is sure and asks first when it isn't; a yes runs exactly what it asked about | [#545](https://github.com/MarkNygaard/niles/pull/545) |
| `voice-hands-off-to-assistant` | A spoken question the assistant must answer gets a holding line at once; the answer is said by that satellite later | [#577](https://github.com/MarkNygaard/niles/pull/577) |
| `voice-hard-to-undo-asks` | By voice, a lock, an alarm or anything that unlocks or disarms is always asked about first, however sure the model is | [#545](https://github.com/MarkNygaard/niles/pull/545) |
| `voice-never-mind` | "Niles, never mind" stops the answer that satellite is still working on | [#565](https://github.com/MarkNygaard/niles/pull/565) |
| `light-all-brightness` | Set brightness for every light in a room simultaneously | [#25](https://github.com/MarkNygaard/niles/pull/25) |
| `light-all-on-off` | Turn all lights in a room on or off at once | [#3](https://github.com/MarkNygaard/niles/pull/3) |
| `light-all-temp` | Set color temperature for every light in a room simultaneously | [#72](https://github.com/MarkNygaard/niles/pull/72) |
| `light-brightness` | Set a light's brightness to a specific percent | [#25](https://github.com/MarkNygaard/niles/pull/25) |
| `light-named-white` | Set a light to a named white such as warm or cool | [#74](https://github.com/MarkNygaard/niles/pull/74) |
| `light-on-off` | Turn a single light on or off by room and name | [#3](https://github.com/MarkNygaard/niles/pull/3) |
| `light-step` | Step a light brighter or dimmer by one increment | [#27](https://github.com/MarkNygaard/niles/pull/27) |
| `light-temp-step` | Step a light warmer or cooler by one color-temperature increment | [#72](https://github.com/MarkNygaard/niles/pull/72) |
| `media-duck` | Temporarily lower volume for voice responses | [#73](https://github.com/MarkNygaard/niles/pull/73) |
| `media-next-previous` | Skip to the next or previous track | [#75](https://github.com/MarkNygaard/niles/pull/75) |
| `media-play-pause` | Play or pause media playback on the active speaker | [#65](https://github.com/MarkNygaard/niles/pull/65) |
| `media-play-song` | A song by name and artist, however it is said, plays straight from Spotify | [#509](https://github.com/MarkNygaard/niles/pull/509) |
| `media-volume-set` | Set the speaker volume to a specific level | [#65](https://github.com/MarkNygaard/niles/pull/65) |
| `media-volume-step` | Raise or lower the speaker volume by one step | [#65](https://github.com/MarkNygaard/niles/pull/65) |
| `podcasts` | A researched two-host episode, voiced by the house's own Kokoro, played in the app or on a Sonos | [#457](https://github.com/MarkNygaard/niles/pull/457) |
| `tv-volume` | The LG TV's own speakers by voice, and a room's volume on its TV when the room has no Sonos | [#403](https://github.com/MarkNygaard/niles/pull/403) |
| `tv-wake-connected-interface` | Turning on the LG TV wakes the interface it is connected by, and every other MAC it reported too | [#409](https://github.com/MarkNygaard/niles/pull/409) |
| `memory-add` | Append a note to the user's persistent memory | [#77](https://github.com/MarkNygaard/niles/pull/77) |
| `memory-remove` | Remove a note from the user's persistent memory | [#77](https://github.com/MarkNygaard/niles/pull/77) |
| `memory-replace` | Replace an existing memory entry | [#77](https://github.com/MarkNygaard/niles/pull/77) |
| `memory-view` | Show the contents of the user's persistent memory | [#77](https://github.com/MarkNygaard/niles/pull/77) |
| `scene-apply` | Restore a previously saved scene by name | [#43](https://github.com/MarkNygaard/niles/pull/43) |
| `scene-delete` | Delete a saved scene by name | [#45](https://github.com/MarkNygaard/niles/pull/45) |
| `scene-list` | List all saved scenes | [#45](https://github.com/MarkNygaard/niles/pull/45) |
| `scene-room-by-name` | "cosy in the living room" saves or applies the living room's cosy when the house has that room | [#466](https://github.com/MarkNygaard/niles/pull/466) |
| `scene-save` | Save the current device states as a named scene | [#43](https://github.com/MarkNygaard/niles/pull/43) |
| `skill-background-review` | Review skill suggestions generated in the background | [#85](https://github.com/MarkNygaard/niles/pull/85) |
| `skill-curator` | Automatic background transitions for stale and archived skills | [#80](https://github.com/MarkNygaard/niles/pull/80) |
| `skill-delete` | Delete a saved skill by name | [#78](https://github.com/MarkNygaard/niles/pull/78) |
| `skill-mint` | Create a new skill from a natural-language description | [#78](https://github.com/MarkNygaard/niles/pull/78) |
| `skill-patch` | Update an existing skill's body while keeping its name | [#78](https://github.com/MarkNygaard/niles/pull/78) |
| `skill-view` | Read the full body of a saved skill | [#78](https://github.com/MarkNygaard/niles/pull/78) |
| `timer-cancel` | Cancel an active timer by name or duration | [#3](https://github.com/MarkNygaard/niles/pull/3) |
| `timer-list` | List all currently active timers | [#3](https://github.com/MarkNygaard/niles/pull/3) |
| `timer-set` | Set a timer for a given duration | [#3](https://github.com/MarkNygaard/niles/pull/3) |
| `voice-training-questions` | Ask about your own runs and workouts from your Strava by voice or chat, and have a week or month added up | [#410](https://github.com/MarkNygaard/niles/pull/410) |
| `voice-training-today` | Ask what your run is today or tomorrow, from your own training plan, with the week's distance and the countdown | [#436](https://github.com/MarkNygaard/niles/pull/436) |

### `tier-two-escalation` — example phrasings

- ask the smart assistant
- escalate this to tier two

### `voice-acts-when-sure` — example phrasings

- yes
- no
- go ahead

### `voice-hands-off-to-assistant` — example phrasings

- what's in my inbox?
- what does the newest mail from the school say?

### `voice-hard-to-undo-asks` — example phrasings

- unlock the front door
- disarm the alarm

### `voice-never-mind` — example phrasings

- never mind
- forget it
- cancel that

### `light-all-brightness` — example phrasings

- set all lights to 75 percent

### `light-all-on-off` — example phrasings

- turn on all the lights
- switch everything off

### `light-all-temp` — example phrasings

- make all the lights warmer

### `light-brightness` — example phrasings

- set the living room light to 50 percent
- dim the hallway to twenty percent

### `light-named-white` — example phrasings

- set the light to warm white
- switch to cool white

### `light-on-off` — example phrasings

- turn on the kitchen light
- switch off the bedroom lamp

### `light-step` — example phrasings

- make it brighter
- dim the light a little

### `light-temp-step` — example phrasings

- make it warmer
- cool down the light

### `media-duck` — example phrasings

- duck the music
- lower the music while you speak

### `media-next-previous` — example phrasings

- next song
- previous track

### `media-play-pause` — example phrasings

- play music
- pause the music

### `media-play-song` — example phrasings

- play Gravity by John Mayer
- play She Was Just a Stranger with Benny G
- put on John Mayer's Gravity

### `media-volume-set` — example phrasings

- set the volume to thirty
- turn the music down to ten

### `media-volume-step` — example phrasings

- turn it up
- make it quieter

### `podcasts` — example phrasings

- make me a quick podcast about the Øresund bridge
- play the podcast about the bridge in the kitchen

### `tv-volume` — example phrasings

- set the TV volume to 20
- turn the TV up
- mute the TV
- volume up in the living room

### `tv-wake-connected-interface` — example phrasings

- turn on the TV

### `memory-add` — example phrasings

- remember that I like the lights dim
- add to my memory

### `memory-remove` — example phrasings

- forget that I like dim lights
- remove from my memory

### `memory-replace` — example phrasings

- update my memory to say I prefer warm white

### `memory-view` — example phrasings

- what do you know about me
- read my memory

### `scene-apply` — example phrasings

- activate movie mode
- set the scene to dinner

### `scene-delete` — example phrasings

- delete the dinner scene
- remove movie mode

### `scene-list` — example phrasings

- what scenes do we have
- list my scenes

### `scene-room-by-name` — example phrasings

- save this as cosy in the living room
- apply cosy in the living room

### `scene-save` — example phrasings

- save this as movie mode
- remember this scene as dinner

### `skill-background-review` — example phrasings

- review my pending skills
- show background skill suggestions

### `skill-curator` — example phrasings

- run the skill curator
- clean up old skills

### `skill-delete` — example phrasings

- delete the bedtime skill
- remove movie night

### `skill-mint` — example phrasings

- save this as a skill called bedtime
- mint a skill named movie night

### `skill-patch` — example phrasings

- update the bedtime skill
- patch movie night

### `skill-view` — example phrasings

- show me the bedtime skill
- what is in movie night

### `timer-cancel` — example phrasings

- cancel the five minute timer
- stop the timer

### `timer-list` — example phrasings

- what timers are running
- list my timers

### `timer-set` — example phrasings

- set a timer for five minutes
- timer ten minutes

### `voice-training-questions` — example phrasings

- how was my week
- how far did I run on Sunday
- what was my pace on my last run

### `voice-training-today` — example phrasings

- what's my run today
- what run do I have tomorrow
- what's on my training plan
