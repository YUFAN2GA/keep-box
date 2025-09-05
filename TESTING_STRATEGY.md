# Keep Box 测试策略与自动化框架

## 🎯 测试目标与质量标准

### 📊 测试覆盖率目标
- **单元测试覆盖率**: ≥ 80%
- **集成测试覆盖率**: ≥ 70%
- **端到端测试覆盖率**: ≥ 60%
- **关键路径覆盖率**: 100%

### 🏆 质量门禁标准
- 所有测试必须通过才能合并代码
- 性能回归测试不能超过基线的10%
- 安全扫描不能有高危漏洞
- 代码覆盖率不能低于当前水平

---

## 🔧 测试技术栈

### Backend Testing (Rust)
```toml
[dev-dependencies]
tokio-test = "0.4"
actix-rt = "2.0"  
serde_json = "1.0"
wiremock = "0.5"
tempfile = "3.0"
proptest = "1.0"
criterion = "0.5"  # 性能测试
```

### Frontend Testing (TypeScript)
```json
{
  "devDependencies": {
    "@testing-library/react": "^13.0.0",
    "@testing-library/jest-dom": "^5.0.0", 
    "@testing-library/user-event": "^14.0.0",
    "jest": "^29.0.0",
    "playwright": "^1.30.0",
    "msw": "^1.0.0",
    "jest-canvas-mock": "^2.4.0"
  }
}
```

### Integration & E2E Testing
```yaml
# docker-compose.test.yml
version: '3.8'
services:
  test-backend:
    build: 
      context: .
      dockerfile: Dockerfile.test
    environment:
      - CONFIG=config.test.toml
      - DATABASE_URL=sqlite::memory:
    
  test-frontend:
    build:
      context: ./frontend
      dockerfile: Dockerfile.test
    environment:
      - REACT_APP_API_URL=http://test-backend:8000
```

---

## 📋 测试分层策略

### 🔬 Level 1: 单元测试 (Unit Tests)

#### Backend 单元测试结构
```rust
// tests/unit/spaces_test.rs
use keep_box::api::spaces::*;
use keep_box::database::models::*;

#[cfg(test)]
mod spaces_tests {
    use super::*;
    use tokio_test;
    
    #[tokio::test]
    async fn test_create_free_space() {
        // Arrange
        let db = setup_test_db().await;
        
        // Act
        let result = create_space(&db, CreateSpaceRequest {
            domain: None,
            duration_days: 7,
            password: None,
            max_users: Some(5),
        }).await;
        
        // Assert
        assert!(result.is_ok());
        let space = result.unwrap();
        assert!(space.domain.len() >= 10);
        assert!(!space.is_premium);
        assert_eq!(space.max_users, 5);
    }
    
    #[tokio::test] 
    async fn test_custom_domain_validation() {
        let db = setup_test_db().await;
        
        // Test invalid characters
        let result = create_space(&db, CreateSpaceRequest {
            domain: Some("test@123".to_string()),
            duration_days: 1,
            password: None,
            max_users: None,
        }).await;
        
        assert!(result.is_err());
        match result.unwrap_err() {
            SpaceError::InvalidDomain(msg) => assert!(msg.contains("invalid characters")),
            _ => panic!("Expected InvalidDomain error"),
        }
    }
    
    // 属性测试 - 生成随机输入验证边界条件
    use proptest::prelude::*;
    
    proptest! {
        #[test]
        fn test_domain_generation_always_valid(
            duration in 1u32..=365,
            max_users in 1u32..=100
        ) {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let db = rt.block_on(setup_test_db());
            
            let result = rt.block_on(create_space(&db, CreateSpaceRequest {
                domain: None,
                duration_days: duration,
                password: None,
                max_users: Some(max_users),
            }));
            
            prop_assert!(result.is_ok());
            let space = result.unwrap();
            prop_assert!(space.domain.chars().all(|c| c.is_alphanumeric()));
        }
    }
}

// 辅助函数
async fn setup_test_db() -> Database {
    let db = Database::new(":memory:").await.unwrap();
    db.migrate().await.unwrap();
    db
}
```

#### Frontend 单元测试结构  
```typescript
// frontend/src/__tests__/SpaceCreator.test.tsx
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { SpaceCreator } from '../components/Space/SpaceCreator';
import { useSpaceStore } from '../stores/spaceStore';

// Mock WebSocket
jest.mock('../hooks/useWebSocket', () => ({
  useWebSocket: () => ({
    connected: true,
    sendMessage: jest.fn(),
  })
}));

describe('SpaceCreator', () => {
  test('should create free space with random domain', async () => {
    const user = userEvent.setup();
    const mockCreateSpace = jest.fn().mockResolvedValue({
      domain: 'abc123defg456.keepbox.space',
      expires_at: new Date(Date.now() + 7 * 24 * 3600 * 1000),
      price: 0,
    });
    
    render(<SpaceCreator onCreateSpace={mockCreateSpace} />);
    
    // Find and click the "Create Free Space" button
    const createButton = screen.getByRole('button', { name: /create free space/i });
    await user.click(createButton);
    
    // Verify the API was called correctly
    await waitFor(() => {
      expect(mockCreateSpace).toHaveBeenCalledWith({
        domain: null,
        duration_days: 7,
        password: null,
        max_users: 5,
      });
    });
  });
  
  test('should validate custom domain input', async () => {
    const user = userEvent.setup();
    render(<SpaceCreator onCreateSpace={jest.fn()} />);
    
    // Switch to premium mode
    const premiumToggle = screen.getByLabelText(/custom domain/i);
    await user.click(premiumToggle);
    
    // Enter invalid domain
    const domainInput = screen.getByLabelText(/domain name/i);
    await user.type(domainInput, 'test@123');
    
    // Verify validation error appears
    await waitFor(() => {
      expect(screen.getByText(/invalid characters/i)).toBeInTheDocument();
    });
  });
  
  // 性能测试
  test('should render within performance budget', () => {
    const startTime = performance.now();
    render(<SpaceCreator onCreateSpace={jest.fn()} />);
    const endTime = performance.now();
    
    // 组件渲染应该在16ms内完成 (60fps)
    expect(endTime - startTime).toBeLessThan(16);
  });
});
```

### 🔗 Level 2: 集成测试 (Integration Tests)

#### API 集成测试
```rust
// tests/integration/api_integration_test.rs  
use actix_web::{test, web, App};
use keep_box::api::*;
use keep_box::database::*;

#[actix_rt::test]
async fn test_space_lifecycle_integration() {
    // Setup test server
    let db = setup_test_database().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(db.clone()))
            .configure(api_routes)
    ).await;
    
    // 1. Create space
    let create_req = test::TestRequest::post()
        .uri("/api/spaces/create")
        .set_json(&serde_json::json!({
            "domain": null,
            "duration_days": 7,
            "max_users": 5
        }))
        .to_request();
    
    let resp = test::call_service(&app, create_req).await;
    assert!(resp.status().is_success());
    
    let space: SpaceResponse = test::read_body_json(resp).await;
    assert!(space.domain.len() >= 10);
    
    // 2. Join space
    let join_req = test::TestRequest::post()
        .uri(&format!("/api/spaces/{}/join", space.domain))
        .set_json(&serde_json::json!({
            "nickname": "TestUser",
            "password": null
        }))
        .to_request();
        
    let resp = test::call_service(&app, join_req).await;
    assert!(resp.status().is_success());
    
    let session: SessionResponse = test::read_body_json(resp).await;
    assert_eq!(session.space_id, space.domain);
    
    // 3. Get space info
    let info_req = test::TestRequest::get()
        .uri(&format!("/api/spaces/{}/info", space.domain))
        .to_request();
        
    let resp = test::call_service(&app, info_req).await;
    assert!(resp.status().is_success());
    
    let info: SpaceInfo = test::read_body_json(resp).await;
    assert_eq!(info.active_users, 1);
}

#[actix_rt::test]
async fn test_websocket_message_flow() {
    let db = setup_test_database().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(db))
            .configure(websocket_routes)
    ).await;
    
    // Create WebSocket connections for 2 users
    let (mut ws1, _) = test::call_service(&app, 
        test::TestRequest::get()
            .uri("/ws/testspace123")
            .to_request()
    ).await.into_ws().await.unwrap();
    
    let (mut ws2, _) = test::call_service(&app,
        test::TestRequest::get()
            .uri("/ws/testspace123") 
            .to_request()
    ).await.into_ws().await.unwrap();
    
    // User 1 sends message
    ws1.send(actix_web_actors::ws::Message::Text(serde_json::to_string(&WsMessage {
        message_type: "chat_message".to_string(),
        user_id: "user1".to_string(),
        content: "Hello World".to_string(),
    }).unwrap())).await.unwrap();
    
    // User 2 should receive the message
    let response = ws2.next().await.unwrap().unwrap();
    match response {
        actix_web_actors::ws::Message::Text(text) => {
            let msg: WsMessage = serde_json::from_str(&text).unwrap();
            assert_eq!(msg.content, "Hello World");
            assert_eq!(msg.user_id, "user1");
        }
        _ => panic!("Expected text message"),
    }
}
```

#### Frontend-Backend 集成测试
```typescript
// frontend/src/__tests__/integration/space-flow.test.ts
import { setupServer } from 'msw/node';
import { rest } from 'msw';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { App } from '../App';

// Mock API server
const server = setupServer(
  rest.post('/api/spaces/create', (req, res, ctx) => {
    return res(ctx.json({
      domain: 'test123space456.keepbox.space',
      expires_at: new Date(Date.now() + 7 * 24 * 3600 * 1000).toISOString(),
      price: 0
    }));
  }),
  
  rest.post('/api/spaces/:domain/join', (req, res, ctx) => {
    return res(ctx.json({
      session_id: 'session123',
      space_id: req.params.domain,
      user_id: 'user123'
    }));
  }),
  
  rest.get('/api/spaces/:domain/info', (req, res, ctx) => {
    return res(ctx.json({
      domain: req.params.domain,
      active_users: 1,
      created_at: new Date().toISOString(),
      expires_at: new Date(Date.now() + 7 * 24 * 3600 * 1000).toISOString()
    }));
  })
);

beforeAll(() => server.listen());
afterEach(() => server.resetHandlers());
afterAll(() => server.close());

describe('Space Creation and Join Flow', () => {
  test('complete user journey: create space -> join -> collaborate', async () => {
    const user = userEvent.setup();
    render(<App />);
    
    // 1. Create space
    const createButton = screen.getByRole('button', { name: /create free space/i });
    await user.click(createButton);
    
    // Wait for space creation
    await waitFor(() => {
      expect(screen.getByText(/test123space456\.keepbox\.space/)).toBeInTheDocument();
    });
    
    // 2. Enter nickname and join
    const nicknameInput = screen.getByLabelText(/nickname/i);
    await user.type(nicknameInput, 'TestUser');
    
    const joinButton = screen.getByRole('button', { name: /join space/i });
    await user.click(joinButton);
    
    // 3. Verify space interface loads
    await waitFor(() => {
      expect(screen.getByText(/collaboration space/i)).toBeInTheDocument();
      expect(screen.getByText(/1 user online/i)).toBeInTheDocument();
    });
    
    // 4. Test basic interactions
    const chatInput = screen.getByPlaceholderText(/type a message/i);
    await user.type(chatInput, 'Hello everyone!');
    await user.keyboard('{Enter}');
    
    await waitFor(() => {
      expect(screen.getByText(/hello everyone!/i)).toBeInTheDocument();
    });
  });
});
```

### 🎪 Level 3: 端到端测试 (E2E Tests)

#### Playwright E2E 测试
```typescript
// e2e/space-collaboration.spec.ts
import { test, expect, Page } from '@playwright/test';

test.describe('Space Collaboration', () => {
  let page1: Page;
  let page2: Page;
  
  test.beforeEach(async ({ browser }) => {
    // Create two browser contexts for multi-user testing
    const context1 = await browser.newContext();
    const context2 = await browser.newContext();
    
    page1 = await context1.newPage();
    page2 = await context2.newPage();
  });
  
  test('multi-user real-time collaboration', async () => {
    // User 1 creates space
    await page1.goto('/');
    await page1.click('button:text("Create Free Space")');
    
    // Wait for space URL and copy it
    const spaceUrlElement = await page1.waitForSelector('[data-testid="space-url"]');
    const spaceUrl = await spaceUrlElement.textContent();
    
    // User 1 joins the space
    await page1.fill('[placeholder="Enter your nickname"]', 'Alice');
    await page1.click('button:text("Join Space")');
    
    // Wait for collaboration interface
    await page1.waitForSelector('[data-testid="collaboration-space"]');
    
    // User 2 joins the same space
    await page2.goto(spaceUrl);
    await page2.fill('[placeholder="Enter your nickname"]', 'Bob');
    await page2.click('button:text("Join Space")');
    await page2.waitForSelector('[data-testid="collaboration-space"]');
    
    // Test real-time chat
    await page1.fill('[placeholder="Type a message..."]', 'Hello Bob!');
    await page1.press('[placeholder="Type a message..."]', 'Enter');
    
    // Verify Bob sees Alice's message
    await expect(page2.locator('text=Hello Bob!')).toBeVisible();
    
    // Test whiteboard collaboration  
    const whiteboard1 = page1.locator('[data-testid="whiteboard-canvas"]');
    const whiteboard2 = page2.locator('[data-testid="whiteboard-canvas"]');
    
    // Alice draws on whiteboard
    await whiteboard1.click({ position: { x: 100, y: 100 } });
    await whiteboard1.dragTo(whiteboard1, { 
      sourcePosition: { x: 100, y: 100 },
      targetPosition: { x: 200, y: 200 } 
    });
    
    // Verify Bob sees the drawing (check canvas data)
    const canvasData1 = await page1.evaluate(() => {
      const canvas = document.querySelector('[data-testid="whiteboard-canvas"]') as HTMLCanvasElement;
      return canvas.toDataURL();
    });
    
    const canvasData2 = await page2.evaluate(() => {
      const canvas = document.querySelector('[data-testid="whiteboard-canvas"]') as HTMLCanvasElement;
      return canvas.toDataURL();
    });
    
    expect(canvasData1).toBe(canvasData2);
    
    // Test file sharing
    const fileInput1 = page1.locator('input[type="file"]');
    await fileInput1.setInputFiles('./test-files/sample.txt');
    
    // Verify file appears in Bob's file list
    await expect(page2.locator('text=sample.txt')).toBeVisible();
  });
  
  test('mobile responsiveness', async ({ browser }) => {
    // Test on mobile viewport
    const context = await browser.newContext({
      viewport: { width: 375, height: 667 } // iPhone size
    });
    const page = await context.newPage();
    
    await page.goto('/');
    
    // Verify mobile-optimized interface
    await expect(page.locator('[data-testid="mobile-nav"]')).toBeVisible();
    
    // Test touch interactions on whiteboard
    const whiteboard = page.locator('[data-testid="whiteboard-canvas"]');
    await whiteboard.dispatchEvent('touchstart', {
      touches: [{ clientX: 100, clientY: 100 }]
    });
    await whiteboard.dispatchEvent('touchmove', {
      touches: [{ clientX: 150, clientY: 150 }]
    });
    await whiteboard.dispatchEvent('touchend', {});
    
    // Verify drawing was created
    const hasDrawing = await page.evaluate(() => {
      const canvas = document.querySelector('[data-testid="whiteboard-canvas"]') as HTMLCanvasElement;
      const ctx = canvas.getContext('2d')!;
      const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);
      return imageData.data.some(pixel => pixel !== 0);
    });
    
    expect(hasDrawing).toBe(true);
  });
  
  test('performance under load', async ({ browser }) => {
    // Create multiple user sessions
    const pages: Page[] = [];
    const userCount = 5;
    
    for (let i = 0; i < userCount; i++) {
      const context = await browser.newContext();
      const page = await context.newPage();
      pages.push(page);
    }
    
    // First user creates space
    await pages[0].goto('/');
    await pages[0].click('button:text("Create Free Space")');
    const spaceUrl = await pages[0].locator('[data-testid="space-url"]').textContent();
    
    // All users join the space
    for (let i = 0; i < userCount; i++) {
      if (i > 0) await pages[i].goto(spaceUrl);
      await pages[i].fill('[placeholder="Enter your nickname"]', `User${i + 1}`);
      await pages[i].click('button:text("Join Space")');
      await pages[i].waitForSelector('[data-testid="collaboration-space"]');
    }
    
    // Measure chat message broadcast performance
    const startTime = Date.now();
    
    await pages[0].fill('[placeholder="Type a message..."]', 'Performance test message');
    await pages[0].press('[placeholder="Type a message..."]', 'Enter');
    
    // Wait for message to appear on all other pages
    await Promise.all(
      pages.slice(1).map(page => 
        page.waitForSelector('text=Performance test message')
      )
    );
    
    const endTime = Date.now();
    const broadcastTime = endTime - startTime;
    
    // Message should broadcast to all users within 500ms
    expect(broadcastTime).toBeLessThan(500);
    
    // Cleanup
    for (const page of pages) {
      await page.close();
    }
  });
});
```

---

## 🚀 自动化测试流程

### 📦 CI/CD Pipeline 集成

#### GitHub Actions 工作流
```yaml
# .github/workflows/test.yml
name: Test Suite

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

jobs:
  backend-tests:
    runs-on: ubuntu-latest
    
    services:
      redis:
        image: redis:7-alpine
        ports:
          - 6379:6379
      postgres:
        image: postgres:15-alpine
        env:
          POSTGRES_PASSWORD: testpassword
          POSTGRES_DB: keepbox_test
        ports:
          - 5432:5432
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Setup Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
        components: rustfmt, clippy
    
    - name: Cache Cargo
      uses: actions/cache@v3
      with:
        path: ~/.cargo
        key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
    
    - name: Run Clippy
      run: cargo clippy -- -D warnings
      
    - name: Run Unit Tests
      run: cargo test -- --test-threads 1
      env:
        DATABASE_URL: postgres://postgres:testpassword@localhost:5432/keepbox_test
        REDIS_URL: redis://localhost:6379
    
    - name: Generate Coverage Report
      run: |
        cargo install cargo-tarpaulin
        cargo tarpaulin --out xml --output-dir coverage/
    
    - name: Upload Coverage to Codecov
      uses: codecov/codecov-action@v3
      with:
        file: ./coverage/cobertura.xml

  frontend-tests:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Setup Node.js
      uses: actions/setup-node@v3
      with:
        node-version: '18'
        cache: 'npm'
        cache-dependency-path: frontend/package-lock.json
    
    - name: Install Dependencies
      run: cd frontend && npm ci
    
    - name: Run ESLint
      run: cd frontend && npm run lint
    
    - name: Run Unit Tests
      run: cd frontend && npm test -- --coverage --watchAll=false
    
    - name: Build Frontend
      run: cd frontend && npm run build
    
    - name: Upload Coverage
      uses: codecov/codecov-action@v3
      with:
        file: ./frontend/coverage/lcov.info

  e2e-tests:
    runs-on: ubuntu-latest
    needs: [backend-tests, frontend-tests]
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Setup Node.js
      uses: actions/setup-node@v3
      with:
        node-version: '18'
        cache: 'npm'
    
    - name: Install Dependencies
      run: npm ci
    
    - name: Install Playwright
      run: npx playwright install --with-deps
    
    - name: Start Services
      run: |
        # Start backend in background
        cargo run --release &
        # Start frontend in background  
        cd frontend && npm start &
        # Wait for services to be ready
        sleep 30
    
    - name: Run E2E Tests
      run: npx playwright test
    
    - name: Upload Test Results
      uses: actions/upload-artifact@v3
      if: failure()
      with:
        name: playwright-report
        path: playwright-report/

  performance-tests:
    runs-on: ubuntu-latest
    needs: [backend-tests]
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Setup Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
    
    - name: Run Benchmark Tests
      run: cargo bench
    
    - name: Upload Performance Results
      uses: actions/upload-artifact@v3
      with:
        name: benchmark-results
        path: target/criterion/
```

### 📊 性能测试自动化

#### Criterion 基准测试
```rust
// benches/space_performance.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use keep_box::api::spaces::*;
use tokio::runtime::Runtime;

fn criterion_benchmark(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let db = rt.block_on(setup_test_db());
    
    c.bench_function("create_space", |b| {
        b.to_async(&rt).iter(|| async {
            let request = CreateSpaceRequest {
                domain: None,
                duration_days: 7,
                password: None,
                max_users: Some(5),
            };
            
            black_box(create_space(&db, request).await)
        })
    });
    
    c.bench_function("websocket_broadcast", |b| {
        b.to_async(&rt).iter(|| async {
            let message = WsMessage {
                message_type: "chat_message".to_string(),
                user_id: "test_user".to_string(),
                content: "test message".to_string(),
            };
            
            // Simulate broadcast to 100 users
            let mut handles = Vec::new();
            for _ in 0..100 {
                let msg = message.clone();
                handles.push(tokio::spawn(async move {
                    black_box(broadcast_message(msg).await)
                }));
            }
            
            futures::future::join_all(handles).await
        })
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
```

### 🔍 自动化质量检查

#### Pre-commit Hooks
```bash
# .githooks/pre-commit
#!/bin/bash

echo "🔍 Running pre-commit checks..."

# Backend checks
echo "📋 Checking Rust code..."
cargo fmt --check || (echo "❌ Rust formatting failed" && exit 1)
cargo clippy -- -D warnings || (echo "❌ Clippy checks failed" && exit 1)
cargo test -- --test-threads 1 || (echo "❌ Backend tests failed" && exit 1)

# Frontend checks  
echo "📋 Checking Frontend code..."
cd frontend
npm run lint || (echo "❌ ESLint failed" && exit 1)
npm run type-check || (echo "❌ TypeScript check failed" && exit 1)  
npm test -- --watchAll=false || (echo "❌ Frontend tests failed" && exit 1)
cd ..

# Security checks
echo "🔐 Running security audit..."
cargo audit || (echo "⚠️ Security vulnerabilities found" && exit 1)
cd frontend && npm audit --audit-level moderate || (echo "⚠️ Frontend security issues found" && exit 1)

echo "✅ All pre-commit checks passed!"
```

---

## 📈 测试数据管理

### 🏗️ 测试数据工厂
```rust
// tests/fixtures/mod.rs
use fake::{Fake, Faker};
use keep_box::database::models::*;

pub struct SpaceFactory;

impl SpaceFactory {
    pub fn create_free_space() -> Space {
        Space {
            id: Faker.fake::<String>(),
            domain: format!("{}.keepbox.space", Faker.fake::<String>()),
            password_hash: None,
            owner_token: Faker.fake::<String>(),
            created_at: Utc::now(),
            expires_at: Utc::now() + Duration::days(7),
            max_users: 5,
            storage_limit: 100 * 1024 * 1024, // 100MB
            is_premium: false,
        }
    }
    
    pub fn create_premium_space(domain: &str) -> Space {
        Space {
            id: Faker.fake::<String>(),
            domain: format!("{}.keepbox.space", domain),
            password_hash: Some("hashed_password".to_string()),
            owner_token: Faker.fake::<String>(),
            created_at: Utc::now(),
            expires_at: Utc::now() + Duration::days(30),
            max_users: 20,
            storage_limit: 1024 * 1024 * 1024, // 1GB
            is_premium: true,
        }
    }
}

pub struct UserSessionFactory;

impl UserSessionFactory {
    pub fn create_session(space_id: &str) -> UserSession {
        UserSession {
            id: Faker.fake::<String>(),
            space_id: space_id.to_string(),
            nickname: Faker.fake::<String>(),
            user_token: Faker.fake::<String>(),
            joined_at: Utc::now(),
            last_seen: Utc::now(),
        }
    }
}
```

### 🎭 Mock 服务
```typescript
// frontend/src/__tests__/mocks/handlers.ts
import { rest } from 'msw';

export const handlers = [
  // Space management APIs
  rest.post('/api/spaces/create', (req, res, ctx) => {
    const body = req.body as any;
    
    if (body.domain) {
      // Premium space
      return res(ctx.json({
        domain: `${body.domain}.keepbox.space`,
        expires_at: new Date(Date.now() + body.duration_days * 24 * 3600 * 1000).toISOString(),
        price: calculatePrice(body.domain, body.duration_days),
        payment_url: `https://pay.keepbox.space/order/${Math.random()}`,
      }));
    } else {
      // Free space
      return res(ctx.json({
        domain: `${Math.random().toString(36).substr(2, 10)}.keepbox.space`,
        expires_at: new Date(Date.now() + 7 * 24 * 3600 * 1000).toISOString(),
        price: 0,
      }));
    }
  }),
  
  // WebSocket message simulation
  rest.post('/api/spaces/:domain/messages', (req, res, ctx) => {
    const { domain } = req.params;
    const body = req.body as any;
    
    // Simulate message broadcast
    setTimeout(() => {
      // In real implementation, this would be handled by WebSocket
      window.dispatchEvent(new CustomEvent('ws-message', {
        detail: {
          type: 'chat_message',
          user_id: body.user_id,
          content: body.content,
          timestamp: new Date().toISOString(),
        }
      }));
    }, 100);
    
    return res(ctx.status(200));
  }),
  
  // File upload simulation
  rest.post('/api/spaces/:domain/files', (req, res, ctx) => {
    return res(ctx.json({
      file_id: Math.random().toString(36),
      filename: 'test-file.txt',
      size: 1024,
      url: '/files/test-file.txt',
      uploaded_at: new Date().toISOString(),
    }));
  }),
];

function calculatePrice(domain: string, days: number): number {
  const basePrice = domain.length <= 3 ? 199 : 
                   domain.length <= 4 ? 99 :
                   domain.length <= 5 ? 49 : 19;
  return basePrice * days;
}
```

---

## 📋 版本测试检查清单

### 🎯 v1.1 测试清单
```markdown
## 空间管理功能测试

### 单元测试
- [ ] 免费空间创建 (随机域名生成)
- [ ] 自定义域名验证
- [ ] 空间过期处理
- [ ] 用户会话管理
- [ ] WebSocket连接处理

### 集成测试  
- [ ] 空间创建API端到端测试
- [ ] 用户加入空间流程
- [ ] WebSocket消息广播
- [ ] 数据库事务处理

### 性能测试
- [ ] 并发空间创建 (100个/秒)
- [ ] WebSocket连接数测试 (1000个连接)
- [ ] 内存使用量监控

### 安全测试
- [ ] 域名注入攻击防护
- [ ] 会话token安全
- [ ] WebSocket消息验证
```

### 🎯 v1.2 测试清单
```markdown
## 实时协作功能测试

### 功能测试
- [ ] 多人实时聊天
- [ ] 白板协作绘画
- [ ] 文件共享同步
- [ ] 消息历史记录

### 兼容性测试
- [ ] 桌面浏览器兼容 (Chrome, Firefox, Safari, Edge)
- [ ] 移动浏览器测试 (iOS Safari, Android Chrome)
- [ ] WebSocket连接稳定性

### 性能测试
- [ ] 20人同时绘画性能
- [ ] 大文件上传处理
- [ ] 弱网络环境测试
```

---

## 🔄 持续改进

### 📊 测试指标监控
- **测试覆盖率趋势**: 每周监控，目标持续提升
- **测试执行时间**: 控制在10分钟内完成完整测试套件
- **缺陷逃逸率**: 生产环境发现的bug数量/版本
- **自动化率**: 自动化测试用例占总测试用例的比例

### 🎯 质量改进行动
1. **每周代码审查会议**: 讨论测试覆盖盲点
2. **月度测试回顾**: 分析缺陷趋势和改进点  
3. **季度测试策略评估**: 调整测试重点和工具选型
4. **年度测试工具升级**: 保持测试技术栈现代化

通过这套完整的测试策略，Keep Box 将建立起高质量的交付能力! 🚀