# Dioxus server functions: path parameters aren't encoded, and are written and read differently

A minimal reproduction for Dioxus 0.7.10 (`packages/fullstack-macro` on `main`
generates the same code).

For a server function like `#[get("/api/echo/:id")]`, the client builds the URL
with a plain `format!`, so each path argument is written with its `Display`
impl and is **not percent-encoded**. The server reads the segment with axum's
`Path` extractor, which percent-decodes it and deserializes it with **serde**.
So:

1. a value containing `/`, `?`, `#` or a percent escape doesn't reach the
   handler as sent, and
2. a type whose `Display` text isn't its serde form compiles, but every call
   fails.

## Run it

```sh
git clone https://github.com/toddobryan/dioxus-path-params-repro
cd dioxus-path-params-repro
./repro.sh
```

`repro.sh` builds a headless server (`--features server`) and a native client
(without it), starts the server on `127.0.0.1:38917` (set `REPRO_PORT` to
change it), runs the client against it, and stops the server. The client
calls the server functions through the code the `#[get]` macro generates, so
the URLs are built exactly as an app's are.

## What you'll see

```text
## 1. String path param: what was sent -> what the handler received

  "plain" -> Ok("plain")
    "a b" -> Ok("a b")
    "a/b" -> Err(error running server function: HTTP 404: null (details: None))   <-- not what was sent
    "a?b" -> Ok("a")   <-- not what was sent
    "a#b" -> Ok("a")   <-- not what was sent
   "100%" -> Ok("100%")
  "a%2Fb" -> Ok("a/b")   <-- not what was sent

4 of 7 values did not arrive as sent.

## 2. Display on the client, serde on the server

u32 42                -> Ok("42")
ItemId { key: "abc" } -> Err(ServerError { message: "HTTP 500: Unsupported type `dioxus_path_params_repro::ItemId`", code: 500, details: None })
```

Expected: all seven strings arrive unchanged, and `ItemId` either works or is
rejected at compile time.

## Files

- `src/lib.rs`: the three server functions (`String`, `u32`, and `ItemId`,
  whose `Display` prints its key but whose serde form is a struct).
- `src/bin/server.rs`: `register_server_functions()` with
  `FullstackState::headless()`.
- `src/bin/client.rs`: calls each server function and prints what came back.
