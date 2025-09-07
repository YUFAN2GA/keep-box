# Changelog

All notable changes to Keep Box will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0-alpha] - 2025-09-07

### Added
- **File-based collaborative workspace system** - Zero-database architecture with file system storage
- **Space management APIs** - Create, join, and manage temporary collaborative spaces
- **WebSocket real-time communication** - Bi-directional real-time messaging support
- **User session management** - JSON-based user session tracking with avatars and permissions
- **Automatic space expiration** - Configurable time-based space cleanup
- **Health check endpoint** - Service status monitoring
- **Comprehensive API documentation** - Complete backend API reference

### Features
- **POST /spaces/create** - Create new collaborative spaces with custom domains
- **POST /spaces/{domain}/join** - Join existing spaces with user sessions
- **GET /spaces/{domain}/info** - Retrieve space information and statistics
- **GET /spaces/health** - Service health status check
- **GET /ws/{domain}** - WebSocket connection establishment
- **File system persistence** - TOML configuration and JSON session storage
- **Random avatar generation** - Emoji and color-based user avatars
- **Permission system** - Role-based access control (chat, whiteboard, file_upload)

### Technical Stack
- Rust 1.47+ with Actix Web 4.11.0
- Actix WebSocket Actors for real-time communication
- File-based storage (JSON/TOML)
- UUID v4 for unique identifiers
- Chrono for timestamp management
- Serde for serialization

### Directory Structure
```
upload/spaces/
├── .global/                    # Global configuration
└── {domain}/                   # Individual space directories
    ├── space.toml             # Space configuration
    ├── stats.json             # Statistics data
    ├── sessions/              # User session files
    ├── chat/                  # Chat message storage
    ├── files/                 # Uploaded files
    └── whiteboard/           # Whiteboard data
```

### Testing
- ✅ All 6 core API endpoints tested and verified
- ✅ WebSocket connection establishment tested
- ✅ File system structure creation validated
- ✅ User session management confirmed
- ✅ Space expiration logic verified
- ✅ Configuration file generation tested

### Configuration
- Default server: `127.0.0.1:8000`
- Default space expiration: 7 days
- Default max users per space: 5
- Default storage limit: 100MB per space

## [0.0.0] - 2025-09-06

### Added
- Initial project setup
- Basic Rust + Actix Web foundation
- Project structure and dependencies

---

**Legend:**
- 🆕 **Added** for new features
- 🔄 **Changed** for changes in existing functionality  
- 🗑️ **Deprecated** for soon-to-be removed features
- ❌ **Removed** for now removed features
- 🔧 **Fixed** for any bug fixes
- 🔒 **Security** for vulnerability fixes