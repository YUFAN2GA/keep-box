# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**Rustypaste** is a minimal file upload/pastebin service written in Rust using the Actix web framework. It allows users to upload files, URLs, and create one-shot links with optional expiration times. The project includes both a Rust backend server and a React frontend located in the `frontend/` directory.

## Development Commands

### Building and Running
```bash
# Build the project (development)
cargo build

# Build for release
cargo build --release

# Run the server
cargo run

# Run with specific config file
CONFIG=config.toml cargo run
```

### Testing
```bash
# Run unit tests (single-threaded to avoid conflicts)
cargo test -- --test-threads 1

# Run integration test fixtures
./fixtures/test-fixtures.sh

# Run frontend tests
cd frontend && npm test
```

### Frontend Development
```bash
# Install dependencies
cd frontend && npm install

# Start development server (with proxy to backend)
cd frontend && npm start

# Build frontend for production
cd frontend && npm run build
```

## Architecture

### Core Components

**Backend (Rust/Actix):**
- `src/main.rs`: Application entry point with configuration hot-reloading, cleanup threads, and HTTP server setup
- `src/server.rs`: Route handlers for file upload/download, serving static files, authentication, and API endpoints
- `src/config.rs`: Configuration management with support for TOML format and environment variables
- `src/paste.rs`: Core paste/file handling logic with support for different paste types (File, RemoteFile, Oneshot, Url, OneshotUrl)
- `src/auth.rs`: Authentication middleware supporting token-based auth
- `src/file.rs`: File system operations and directory management
- `src/middleware.rs`: Custom middleware including content length limiting

**Frontend (React/TypeScript):**
- `frontend/src/App.tsx`: Main React application
- `frontend/src/Uploader.tsx`: File upload component
- Proxies to backend at `http://localhost:8000` during development

### Key Features
- **Multiple paste types**: Regular files, remote URLs, one-shot (view-once) files/URLs
- **Configuration hot-reloading**: Changes to `config.toml` are automatically applied
- **Automatic cleanup**: Background thread removes expired files based on configuration
- **Authentication**: Token-based authentication with support for multiple tokens
- **Custom filenames**: Support for pet names, alphanumeric strings, or custom patterns
- **MIME type handling**: Configurable MIME type overrides and blacklists

### Directory Structure
- `upload/`: Default upload directory (configurable)
- `upload/oneshot/`: One-time accessible files
- `upload/url/`: URL redirects
- `upload/oneshot_url/`: One-time URL redirects

### Configuration
The server uses `config.toml` for configuration with sections:
- `[server]`: Network settings, upload paths, authentication
- `[paste]`: File naming, MIME handling, expiration settings
- `[landing_page]`: Custom landing page content

Authentication can be configured via:
- `AUTH_TOKEN` environment variable
- `auth_tokens` array in config file
- `AUTH_TOKENS_FILE` for file-based token lists

## Development Notes

- The server runs on `127.0.0.1:8000` by default
- Frontend development server proxies API calls to the backend
- Test fixtures in `fixtures/` directory provide comprehensive integration testing
- Configuration changes are automatically reloaded without server restart
- The cleanup thread runs independently to remove expired files based on the `delete_expired_files` configuration