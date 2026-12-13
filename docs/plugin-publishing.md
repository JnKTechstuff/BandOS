# Publish a BandOS plugin

BandOS uses public GitHub repositories as its free plugin catalog. You do not
need a BandOS account or a separate hosting service.

1. Create a public GitHub repository and add the topic `bandos-plugin`.
2. Put a Rhai script in the repository, such as `main.rhai`.
3. Add `bandos-plugin.json` to the repository root:

```json
{
  "schema_version": 1,
  "name": "My plugin",
  "description": "A short, plain-language description.",
  "version": "0.1.0",
  "entrypoint": "main.rhai",
  "models": ["ZV901"],
  "capabilities": ["clock.advance"],
  "rating_issue": 1
}
```

`models` are simulator model codes: ZV901 (Integra), ZV902 (Goggles 3), ZV300
(N3), and ZV900 (Goggles 2). Declare only models you have actually tested in
the simulator. This is not a claim of on-device compatibility. The app filters
the catalog using a USB model hint when it can identify one.

Create a GitHub issue for ratings and set `rating_issue` to its number. The app
reads comments in the form `BandOS rating: 1/5` through `BandOS rating: 5/5`.
It uses the most recent rating per GitHub user among the first 100 comments.
Posting a rating opens that issue in the user's browser; GitHub sign-in is
required to comment.

A plugin script can define `fn on_event(event_type, time_ms)` and return a
string to add to the simulator event log. See the
[example plugin](../app/examples/heartbeat.rhai).

Community plugins are untrusted code. BandOS asks before downloading one;
review its repository before installing it. Plugins run in the simulator and
are not deployed to goggles at this stage.
