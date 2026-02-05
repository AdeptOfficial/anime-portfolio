# Anime Portfolio

A Rust web API that fetches and displays anime watch lists from AniList.

## Features

- Fetch user anime lists from AniList GraphQL API
- Filter by watch status (Watching, Completed, Planned, Dropped, Paused)
- View anime statistics (total count, episodes watched, average score)

## Tech Stack

- **axum** - Web framework
- **tokio** - Async runtime
- **reqwest** - HTTP client
- **serde** - JSON serialization

## Project Structure

```
src/
├── main.rs              # Server entry point
├── routes.rs            # Route definitions
├── handlers.rs          # Request handlers
├── error.rs             # Error types
├── anilist/
│   ├── client.rs        # AniList API client
│   └── types.rs         # API response structs
└── models/
    ├── anime.rs         # Anime & WatchStatus
    ├── user.rs          # UserProfile
    └── stats.rs         # AnimeStats
```

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/user/{username}` | Get user profile and anime list |
| GET | `/api/user/{username}/stats` | Get user statistics |
| GET | `/api/user/{username}/list?status=watching` | Get anime by status |

## Getting Started

```bash
# Run the server
cargo run

# Run in release mode
cargo run --release
```

## Resources

- [AniList API Docs](https://anilist.gitbook.io/anilist-apiv2-docs)
- [AniList GraphQL Playground](https://anilist.co/graphiql)
