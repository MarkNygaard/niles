# Changelog

## [0.15.0](https://github.com/MarkNygaard/niles/compare/v0.14.1...v0.15.0) (2026-12-06)


### Features

* **niles-bin:** a spoken question the fast model can't handle goes to the assistant, answered later ([#577](https://github.com/MarkNygaard/niles/issues/577)) ([f201a90](https://github.com/MarkNygaard/niles/commit/f201a9005fafbdfc60e4e931e513c9aafe9d5097))


### Fixes

* **niles-bin:** a long research answer isn't lost when the assistant runs out of steps (NIL-112) ([#578](https://github.com/MarkNygaard/niles/issues/578)) ([6e76099](https://github.com/MarkNygaard/niles/commit/6e76099a7d5dfcd828e4e5ed9f4353ae037f89c3))
* **web:** coming back to the chat opens it at the newest message (NIL-110) ([#575](https://github.com/MarkNygaard/niles/issues/575)) ([3f8245e](https://github.com/MarkNygaard/niles/commit/3f8245e936d2db7ca7fba18feaafe5e422bb09c2))

## [0.14.1](https://github.com/MarkNygaard/niles/compare/v0.14.0...v0.14.1) (2026-12-06)


### Fixes

* **niles-tools:** Claude Code gets a whole artifact page in one artifact_get (NIL-109) ([#572](https://github.com/MarkNygaard/niles/issues/572)) ([71332f1](https://github.com/MarkNygaard/niles/commit/71332f1ab07f51282f24b03bc26c21b1e16df739))

## [0.14.0](https://github.com/MarkNygaard/niles/compare/v0.13.0...v0.14.0) (2026-12-05)


### Features

* rename a conversation from the Conversations list (NIL-108) ([#570](https://github.com/MarkNygaard/niles/issues/570)) ([5610328](https://github.com/MarkNygaard/niles/commit/5610328578147eed26a77a5b27461dcdc23daff8))
* stop Niles mid-answer, with a Stop button in the chat and "never mind" by voice (NIL-104) ([#565](https://github.com/MarkNygaard/niles/issues/565)) ([6ad1a8a](https://github.com/MarkNygaard/niles/commit/6ad1a8a43b7e5f8937a405f535434428eb796749))


### Fixes

* "Say my name like" is used only when Niles speaks (NIL-105) ([#566](https://github.com/MarkNygaard/niles/issues/566)) ([8c56330](https://github.com/MarkNygaard/niles/commit/8c56330862d7ca48c0d939db58326c25f95da86b))
* **niles-bin:** a change to an artifact's page edits the page there is (NIL-107) ([#569](https://github.com/MarkNygaard/niles/issues/569)) ([d8733ad](https://github.com/MarkNygaard/niles/commit/d8733adb95fac338bd778f77bad47b5cf932c3f7))
* the heating flame fills only when the valve is at least 10% open, and the heating sheet shows the opening (NIL-106) ([#567](https://github.com/MarkNygaard/niles/issues/567)) ([7e5c2ef](https://github.com/MarkNygaard/niles/commit/7e5c2ef94ddc265b055d120cac93e30cc9837891))

## [0.13.0](https://github.com/MarkNygaard/niles/compare/v0.12.0...v0.13.0) (2026-12-05)


### Features

* **web:** your own menu, and artifacts on it from the share menu (NIL-103) ([#562](https://github.com/MarkNygaard/niles/issues/562)) ([afc62a9](https://github.com/MarkNygaard/niles/commit/afc62a9c1b34f742c6b4f0afd41aa842cc72b181))


### Fixes

* **web:** a favicon made for the browser tab, rounded with transparent corners (NIL-100) ([#560](https://github.com/MarkNygaard/niles/issues/560)) ([62d531c](https://github.com/MarkNygaard/niles/commit/62d531ceb496039d62e6472bcb8b98f950c45428))
* **web:** no sideways scrolling on a phone, and the chat's end stays in view when the keyboard closes (NIL-102) ([#561](https://github.com/MarkNygaard/niles/issues/561)) ([e7141b8](https://github.com/MarkNygaard/niles/commit/e7141b81acfdf444b08142b2505a874961d0903a))
* **web:** on a phone the chat's field starts one line tall and the Niles avatar is a little smaller (NIL-101) ([#559](https://github.com/MarkNygaard/niles/issues/559)) ([13ad1b7](https://github.com/MarkNygaard/niles/commit/13ad1b7dcb7f52b828112356e151a15542c45f95))

## [0.12.0](https://github.com/MarkNygaard/niles/compare/v0.11.0...v0.12.0) (2026-12-05)


### Features

* **chat:** pin a conversation so it stays at the top of the list (NIL-95) ([#553](https://github.com/MarkNygaard/niles/issues/553)) ([a5facf5](https://github.com/MarkNygaard/niles/commit/a5facf59d7ccf417d6db3950327ac18dd4f63f89))
* **dashboard:** a room card's flame is filled while its heating is running (NIL-98) ([#556](https://github.com/MarkNygaard/niles/issues/556)) ([2ed7556](https://github.com/MarkNygaard/niles/commit/2ed75562dc9b51bd425490e47b2dc2eb9982f473))
* **schedules:** a schedule allowed when it's made to act on one saved login's sites (NIL-87) ([#544](https://github.com/MarkNygaard/niles/issues/544)) ([12a4afd](https://github.com/MarkNygaard/niles/commit/12a4afdd4d05a6278b47ed779d9f6d6015e64b3d))
* **web:** your messages in gray, rounder corners in the chat, and a taller panel tab bar (NIL-94) ([#551](https://github.com/MarkNygaard/niles/issues/551)) ([141638f](https://github.com/MarkNygaard/niles/commit/141638fffde9ba0da756b4933a477685ebf75f04))


### Fixes

* **mail:** a reply sent from an Outlook account keeps its line breaks (NIL-96) ([#555](https://github.com/MarkNygaard/niles/issues/555)) ([c367cd0](https://github.com/MarkNygaard/niles/commit/c367cd079a288063390b619299f250a93b9af561))
* **web:** a new card or an updated artifact in the chat scrolls into view (NIL-97) ([#554](https://github.com/MarkNygaard/niles/issues/554)) ([076d869](https://github.com/MarkNygaard/niles/commit/076d8693af5c34535bf7ebb1c546fa3acf9173ce))
* **web:** chat messages at 17 px on a phone and 15 px on a computer (NIL-99) ([#557](https://github.com/MarkNygaard/niles/issues/557)) ([b999b1c](https://github.com/MarkNygaard/niles/commit/b999b1cdb9cc1bc5f4e6283b333a772b6497a086))
* **web:** no focus ring on the message box, and on a phone a bigger Niles with a longer fade under it (NIL-93) ([#550](https://github.com/MarkNygaard/niles/issues/550)) ([f1dc661](https://github.com/MarkNygaard/niles/commit/f1dc6611fd7636d273441c2b505b993acfd47ade))

## [0.11.0](https://github.com/MarkNygaard/niles/compare/v0.10.0...v0.11.0) (2026-12-05)


### Features

* **browsing:** the chat's small browser view steps aside while the Browser tab shows the page (NIL-86) ([#543](https://github.com/MarkNygaard/niles/issues/543)) ([aa6a561](https://github.com/MarkNygaard/niles/commit/aa6a561bd4fafe1f8b298714323f84157c54bb00))
* **vault:** a list beside each login's detail, site icons, activity by day, and scanning an authenticator's QR code (NIL-85) ([#541](https://github.com/MarkNygaard/niles/issues/541)) ([b167638](https://github.com/MarkNygaard/niles/commit/b167638dfb6fd38535249f9fc6472e8f4580ba2d))
* **voice:** Niles acts when it is sure what was asked and asks first when it isn't (NIL-88) ([#545](https://github.com/MarkNygaard/niles/issues/545)) ([9340963](https://github.com/MarkNygaard/niles/commit/93409639549955d50e52db5885428b5b2bfe8280))
* **web:** the chat's message field is one box, with the buttons on its bottom row (NIL-91) ([#548](https://github.com/MarkNygaard/niles/issues/548)) ([6ecf738](https://github.com/MarkNygaard/niles/commit/6ecf7389292863f28e503bf6b9b3a172ab2a487d))


### Fixes

* **docker:** fetch ONNX Runtime from NuGet, since the GitHub release download is gone (NIL-89) ([#546](https://github.com/MarkNygaard/niles/issues/546)) ([11aa2b1](https://github.com/MarkNygaard/niles/commit/11aa2b13f8c8f2f362606313c4d136ddb71ea125))
* **web:** a pasted picture in the chat keeps its proportions (NIL-90) ([#547](https://github.com/MarkNygaard/niles/issues/547)) ([f393a6c](https://github.com/MarkNygaard/niles/commit/f393a6cb087573cb94c37c5b782ddf3a4ce89660))

## [0.10.0](https://github.com/MarkNygaard/niles/compare/v0.9.0...v0.10.0) (2026-11-18)


### Features

* **browsing:** Niles closes cookie and newsletter popups, picks a size with no card, and the live view enlarges (NIL-84) ([#539](https://github.com/MarkNygaard/niles/issues/539)) ([1418fe6](https://github.com/MarkNygaard/niles/commit/1418fe62c04553f0c4f25f1f115a13f95bcbedbe))
* **browsing:** the chat shows Niles's browser while it works, and says when a site refuses it (NIL-83) ([#537](https://github.com/MarkNygaard/niles/issues/537)) ([b6caa6f](https://github.com/MarkNygaard/niles/commit/b6caa6f17c9c144cbd130ffe8fa31597c5f6631d))

## [0.9.0](https://github.com/MarkNygaard/niles/compare/v0.8.0...v0.9.0) (2026-11-17)


### Features

* **browsing:** watch Niles's browser live, take it over, give it back; a CAPTCHA hands it over (NIL-82) ([#534](https://github.com/MarkNygaard/niles/issues/534)) ([1ac2c4d](https://github.com/MarkNygaard/niles/commit/1ac2c4dc43be2b0ac290ca384ad041aa9f1afc8f))

## [0.8.0](https://github.com/MarkNygaard/niles/compare/v0.7.0...v0.8.0) (2026-11-17)


### Features

* each person's own MCP servers under My profile, only in their written chat (NIL-80) ([#530](https://github.com/MarkNygaard/niles/issues/530)) ([a2e7469](https://github.com/MarkNygaard/niles/commit/a2e746932851dde676ccccd3d336a010520aa827))
* each person's own schedules under My profile, answered by the assistant as them (NIL-81) ([#532](https://github.com/MarkNygaard/niles/issues/532)) ([f9e60b9](https://github.com/MarkNygaard/niles/commit/f9e60b9259b983e4eb4ead147f6b0623bf7282f3))

## [0.7.0](https://github.com/MarkNygaard/niles/compare/v0.6.0...v0.7.0) (2026-11-07)


### Features

* **add-ons:** no Custom badge on Niles's own add-ons, and a Devices group (NIL-57) ([#494](https://github.com/MarkNygaard/niles/issues/494)) ([b5edfb1](https://github.com/MarkNygaard/niles/commit/b5edfb12d2fdb08d6aead3296ebd6481d9eae5d8))
* **artifacts:** a new trip or training plan comes with its own page, the built-in view only a fallback (NIL-66) ([#506](https://github.com/MarkNygaard/niles/issues/506)) ([8de9a90](https://github.com/MarkNygaard/niles/commit/8de9a905dd16b5eb7bbbb6776fd213f897239700))
* **firmware:** wake word round 3, trained on the film false wakes (NIL-69) ([#515](https://github.com/MarkNygaard/niles/issues/515)) ([a632392](https://github.com/MarkNygaard/niles/commit/a632392696af8235f03af1f1b5027077f4489f2b))
* **history:** device and command history in Postgres, on by default (NIL-67) ([#508](https://github.com/MarkNygaard/niles/issues/508)) ([c629f75](https://github.com/MarkNygaard/niles/commit/c629f755b0efb6450f4f722748739cfafd95d5d1))
* say when a restart waits, and restart Niles from the app (NIL-14) ([#507](https://github.com/MarkNygaard/niles/issues/507)) ([4ef789a](https://github.com/MarkNygaard/niles/commit/4ef789a8b6fb8da6e1148a096f347b7f8d9a88da))
* show which Niles runs and whether a newer image is published (NIL-13) ([#516](https://github.com/MarkNygaard/niles/issues/516)) ([1ac488d](https://github.com/MarkNygaard/niles/commit/1ac488d8616f8aabb553a94cadc180e9ed426c1b))


### Fixes

* **music:** a song is asked for by title and artist, however it was said (NIL-68) ([#509](https://github.com/MarkNygaard/niles/issues/509)) ([f9d8a7c](https://github.com/MarkNygaard/niles/commit/f9d8a7cceb357668a318cebf9db81c5660aa28ce))
* **niles-plugins:** link speech-stream at 0.6.0 under its WIT name (NIL-62) ([#500](https://github.com/MarkNygaard/niles/issues/500)) ([14d0945](https://github.com/MarkNygaard/niles/commit/14d09452ecfca01467e97c1f8cc7a0a06ec155f4))
* **scenes:** the model can apply a scene, and Niles never says it did what no tool did (NIL-71) ([#517](https://github.com/MarkNygaard/niles/issues/517)) ([3e05cb8](https://github.com/MarkNygaard/niles/commit/3e05cb8a8fdd13e656692e17fc5a4c351364932d))
* **web:** the header stays at the top on a phone, as on a desk (NIL-63) ([#502](https://github.com/MarkNygaard/niles/issues/502)) ([2734887](https://github.com/MarkNygaard/niles/commit/2734887c54687381e9d03ea84d81678e4e5a1337))

## [0.6.0](https://github.com/MarkNygaard/niles/compare/v0.5.0...v0.6.0) (2026-10-24)


### Features

* **add-ons:** several add-ons in one repo, as owner/repo/name (NIL-49) ([#491](https://github.com/MarkNygaard/niles/issues/491)) ([394f4ef](https://github.com/MarkNygaard/niles/commit/394f4efa1f08dce49709b22855b68ef85c9f9189))


### Fixes

* **tts:** talk to the current Piper (/synthesize), and follow a changed Piper address without a restart (NIL-47) ([#487](https://github.com/MarkNygaard/niles/issues/487)) ([967ace6](https://github.com/MarkNygaard/niles/commit/967ace6fd9b7eeb941af46f49ac829fe695cafff))

## [0.5.0](https://github.com/MarkNygaard/niles/compare/v0.4.0...v0.5.0) (2026-10-22)


### Features

* **add-ons:** browse the add-on library, with install counts and no telemetry (NIL-35) ([#469](https://github.com/MarkNygaard/niles/issues/469)) ([d9514cc](https://github.com/MarkNygaard/niles/commit/d9514cc529680f6f13448a2d0e11fd7baef9a33a))
* **artifacts:** edit saved items by part, and a timed-out change becomes a job (NIL-37) ([#474](https://github.com/MarkNygaard/niles/issues/474)) ([bca213a](https://github.com/MarkNygaard/niles/commit/bca213aaae54c9d656fa2461acbccd565b02f09f))
* notifications page behind a bell; the dashboard is only the house (NIL-46) ([#483](https://github.com/MarkNygaard/niles/issues/483)) ([13f45dd](https://github.com/MarkNygaard/niles/commit/13f45dddae0f1cc729e36f3481bf7831fe146ef2))
* **plugins:** host-managed speech sessions (NIL-42) ([#482](https://github.com/MarkNygaard/niles/issues/482)) ([d5a47cc](https://github.com/MarkNygaard/niles/commit/d5a47cc93344baf9eb860a073481beffb44e7b7f))
* **plugins:** host-managed WebSocket support (NIL-36) ([#470](https://github.com/MarkNygaard/niles/issues/470)) ([e11a5c7](https://github.com/MarkNygaard/niles/commit/e11a5c7bf41e33ebe10379fb38866f724ee6f004))
* **plugins:** room-only announcements with tracked delivery outcomes (NIL-43) ([#484](https://github.com/MarkNygaard/niles/issues/484)) ([a8595d2](https://github.com/MarkNygaard/niles/commit/a8595d246447d616f092179bf08f1fecd9ec628d))
* push a notification when something waits for approval (NIL-16) ([#485](https://github.com/MarkNygaard/niles/issues/485)) ([254c23d](https://github.com/MarkNygaard/niles/commit/254c23dc4200e6996b9340789acfdb71d1f5b261))
* **site:** getniles.app: a landing page, the docs and the add-on library ([#475](https://github.com/MarkNygaard/niles/issues/475)) ([73e5147](https://github.com/MarkNygaard/niles/commit/73e5147bb3822ee66c905ada2af37b5767be0473))
* **web:** a share menu on an open artifact, with Word and Markdown downloads ([#472](https://github.com/MarkNygaard/niles/issues/472)) ([4160427](https://github.com/MarkNygaard/niles/commit/4160427a126e966c1f507d08447eb6983d77c65d))

## [0.4.0](https://github.com/MarkNygaard/niles/compare/v0.3.0...v0.4.0) (2026-10-17)


### Features

* **assistant:** Niles's assistant writes by the unslop rules ([#461](https://github.com/MarkNygaard/niles/issues/461)) ([4e719b7](https://github.com/MarkNygaard/niles/commit/4e719b7a5bcccd7c8df04d1308e635ed0f298571))
* **podcasts:** research a topic, make a two-host episode — Kokoro voices, an R2 add-on, Sonos playback (NIL-6) ([#457](https://github.com/MarkNygaard/niles/issues/457)) ([5364179](https://github.com/MarkNygaard/niles/commit/5364179565b7999b5ac8933668f338b044dc564b))


### Fixes

* **auth:** undo can't empty the allowlist, a warning when sign-in is off, and the model can't change who signs in ([#462](https://github.com/MarkNygaard/niles/issues/462)) ([f9c6458](https://github.com/MarkNygaard/niles/commit/f9c64581334c408dec4b6f503c637a317efcf5ed))
* lights keep manual mode, room scenes by name, house announcements, notification history and the Linear webhook ([#466](https://github.com/MarkNygaard/niles/issues/466)) ([042ef5d](https://github.com/MarkNygaard/niles/commit/042ef5de49490e02644e2bad216ff2bc71f6f8a6))
