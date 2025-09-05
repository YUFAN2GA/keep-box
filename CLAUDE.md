# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**Keep Box** is an instant collaboration space platform that evolved from Rustypaste. It provides zero-barrier collaborative workspaces for temporary group interactions, supporting mixed online/offline scenarios and multi-device sharing. The platform combines file sharing, real-time chat, collaborative whiteboard, and 3D avatar video chat in a single accessible space.

**Evolution Path**: Simple file sharing → Instant collaboration space with 3D avatars and real-time tools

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

### Development vs Production Deployment

**Development Mode:**
```bash
# Run backend directly (foreground process)
cargo run
# or with specific config
CONFIG=config.toml ./target/debug/keep-box

# Optional: Run frontend dev server separately (port 3000, proxies to backend:8000)
cd frontend && npm start
```

**Production Deployment on Ubuntu:**
- Uses systemd service for process management
- Runs as dedicated `keep-box` system user for security isolation
- Automatic startup, monitoring, and restart capabilities
- Static file serving integrated into backend (no separate frontend server needed)
- See `release/QUICKSTART.md` for detailed deployment principles and `release/deploy.sh` for automated setup

## 📁 Project Management Framework

### 📋 Document Index - Understanding Current Progress

**For New Team Members or Project Updates:**

1. **Start Here - Current Status**: 
   - Read [PROJECT_STRUCTURE.md](./PROJECT_STRUCTURE.md) for project overview and document index
   - Check [DEVELOPMENT_PLAN.md](./DEVELOPMENT_PLAN.md) for current version progress and next milestones

2. **Understanding the Vision**:
   - [PRD.md](./PRD.md) - Complete product requirements and business model
   - [TECHNICAL_ROADMAP.md](./TECHNICAL_ROADMAP.md) - Technical implementation path and architecture decisions

3. **Daily Development Work**:
   - This file (CLAUDE.md) - Development commands and technical guidelines
   - [TESTING_STRATEGY.md](./TESTING_STRATEGY.md) - Testing approach and quality gates

4. **Release Management**:
   - [CHANGELOG.md](./CHANGELOG.md) - Version history and release notes

### 🎯 Quick Project Status Check

```bash
# Check current development phase
grep -A 10 "## 📅 开发时间线概览" DEVELOPMENT_PLAN.md

# See what's currently in progress  
grep -B 2 -A 5 "🔄 计划中\|进行中" DEVELOPMENT_PLAN.md

# Check recent changes
head -20 CHANGELOG.md

# Verify all tests pass
cargo test -- --test-threads 1 && cd frontend && npm test
```

### 📊 Current Development Phase

**We are currently in**: v1.1 - Collaboration Foundation (Week 1-2)

**Key Focus**: Building space management system and WebSocket real-time communication

**Next Major Milestone**: v1.2 - Real-time collaboration tools (chat + whiteboard)

### 🔍 Finding Relevant Files for Current Work

**Space Management (v1.1)**:
- Backend: `src/api/spaces.rs`, `src/websocket/mod.rs`, `src/database/`
- Frontend: `frontend/src/stores/spaceStore.ts`, `frontend/src/hooks/useWebSocket.ts`
- Tests: `tests/integration/space-*.rs`, `frontend/src/__tests__/`

**Real-time Collaboration (v1.2 upcoming)**:
- Backend: `src/websocket/collaboration.rs`, `src/api/realtime.rs`
- Frontend: `frontend/src/components/Collaboration/`, `frontend/src/hooks/useWhiteboard.ts`

**3D Avatar System (v2.0 future)**:
- Frontend: `frontend/src/components/Avatar/`, `frontend/src/utils/webrtc.ts`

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