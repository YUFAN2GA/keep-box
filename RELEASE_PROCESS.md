# Keep Box 版本控制与发布流程

## 🌲 Git 工作流策略

### 🔀 分支策略 (Git Flow)
```
main (生产环境)
├── develop (开发集成分支)  
│   ├── feature/space-management (功能分支)
│   ├── feature/realtime-chat (功能分支)
│   └── feature/3d-avatars (功能分支)
├── release/v1.1 (发布分支)
├── release/v1.2 (发布分支)  
└── hotfix/critical-bug-fix (热修复分支)
```

### 📋 分支管理规则
| 分支类型 | 命名规范 | 生命周期 | 合并目标 |
|----------|----------|----------|----------|
| **main** | `main` | 永久 | - |
| **develop** | `develop` | 永久 | main |
| **feature** | `feature/功能名称` | 临时 | develop |
| **release** | `release/v版本号` | 临时 | main + develop |
| **hotfix** | `hotfix/简短描述` | 临时 | main + develop |

### 🔄 提交消息规范 (Conventional Commits)
```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

**提交类型**:
- `feat`: 新功能
- `fix`: 修复bug
- `docs`: 文档更新
- `style`: 代码风格修改 (不影响逻辑)
- `refactor`: 重构 (既不是新功能也不是修复)
- `perf`: 性能优化
- `test`: 测试相关
- `chore`: 构建过程或工具变更

**示例**:
```
feat(spaces): add custom domain validation
fix(websocket): resolve connection timeout issue
docs: update API documentation for v1.1
test(integration): add space creation flow tests
```

---

## 🚀 发布流程

### 📅 发布节奏
- **Major版本** (v1.0, v2.0): 每季度，重大功能变更
- **Minor版本** (v1.1, v1.2): 每月，新功能添加
- **Patch版本** (v1.1.1, v1.1.2): 按需，bug修复和小改进
- **Hotfix版本** (v1.1.1-hotfix.1): 紧急，生产环境严重问题

### 🎯 版本发布清单

#### 📋 Pre-Release 检查 (发布前1周)
```markdown
## v1.1 发布前检查清单

### 📝 代码质量
- [ ] 所有feature分支已合并到develop
- [ ] 代码审查完成率 100%
- [ ] 静态分析工具检查通过
- [ ] 技术债务文档更新

### 🧪 测试验证
- [ ] 单元测试覆盖率 ≥ 80%
- [ ] 集成测试全部通过
- [ ] E2E测试在staging环境验证
- [ ] 性能基准测试无回归
- [ ] 安全扫描无高危漏洞

### 📚 文档完整性
- [ ] API文档与代码同步
- [ ] 用户文档更新完成
- [ ] CHANGELOG.md记录所有变更
- [ ] 部署文档验证无误

### 🏗️ 环境准备
- [ ] staging环境部署成功
- [ ] 数据库迁移脚本测试
- [ ] 配置文件模板更新
- [ ] 回滚方案准备完成

### 👥 团队协调
- [ ] 发布计划团队确认
- [ ] 客服团队培训完成
- [ ] 市场宣传材料准备
- [ ] 监控告警规则设置
```

#### 🎪 Release Day 流程
```bash
#!/bin/bash
# release-v1.1.sh - 发布执行脚本

set -e

VERSION="v1.1.0"
RELEASE_BRANCH="release/${VERSION}"

echo "🚀 Starting release process for ${VERSION}"

# 1. 创建发布分支
git checkout develop
git pull origin develop
git checkout -b ${RELEASE_BRANCH}

# 2. 更新版本号
echo "📝 Updating version numbers..."
sed -i "s/version = \".*\"/version = \"${VERSION#v}\"/" Cargo.toml
sed -i "s/\"version\": \".*\"/\"version\": \"${VERSION#v}\"/" frontend/package.json

# 3. 生成变更日志
echo "📋 Generating changelog..."
git-chglog --next-tag ${VERSION} > CHANGELOG.md

# 4. 提交版本更新
git add .
git commit -m "chore: bump version to ${VERSION}"

# 5. 运行完整测试套件
echo "🧪 Running test suite..."
cargo test -- --test-threads 1
cd frontend && npm test -- --watchAll=false && cd ..

# 6. 构建生产版本
echo "🔨 Building production artifacts..."
cargo build --release
cd frontend && npm run build && cd ..

# 7. 创建发布PR
echo "📤 Creating release pull request..."
gh pr create \
  --title "Release ${VERSION}" \
  --body "$(cat <<EOF
## Release Summary
Version: ${VERSION}
Target: main

## What's Changed
$(git log develop...${RELEASE_BRANCH} --pretty=format:"- %s (%h)")

## Pre-release Checklist
- [x] All tests passing
- [x] Documentation updated  
- [x] Version numbers bumped
- [x] Changelog generated

## Post-merge Actions
- [ ] Deploy to production
- [ ] Create GitHub release
- [ ] Update documentation site
- [ ] Announce to users
EOF
)" \
  --base main \
  --head ${RELEASE_BRANCH}

echo "✅ Release PR created. Review and merge to complete release."
```

#### 📦 Post-Release 流程
```bash
#!/bin/bash
# post-release.sh - 发布后执行脚本

VERSION="v1.1.0"

echo "📦 Post-release actions for ${VERSION}"

# 1. 创建GitHub Release
echo "🏷️ Creating GitHub release..."
gh release create ${VERSION} \
  --title "Keep Box ${VERSION}" \
  --notes "$(extract_changelog.sh ${VERSION})" \
  --prerelease false \
  target/release/keep-box \
  frontend/build.tar.gz

# 2. 部署到生产环境
echo "🚀 Deploying to production..."
./deploy/production-deploy.sh ${VERSION}

# 3. 更新Docker镜像
echo "🐳 Building and pushing Docker images..."
docker build -t keepbox/keep-box:${VERSION} .
docker build -t keepbox/keep-box:latest .
docker push keepbox/keep-box:${VERSION}
docker push keepbox/keep-box:latest

# 4. 合并到develop并清理
echo "🔄 Merging back to develop..."
git checkout develop
git merge main
git push origin develop
git branch -d release/${VERSION}

# 5. 发送发布通知
echo "📢 Sending release notifications..."
./scripts/notify-release.sh ${VERSION}

echo "✅ Post-release actions completed."
```

---

## 🏭 自动化部署

### 🎯 CI/CD Pipeline
```yaml
# .github/workflows/release.yml
name: Release Pipeline

on:
  push:
    tags:
      - 'v*'

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v3
    
    - name: Run Test Suite
      run: |
        cargo test -- --test-threads 1
        cd frontend && npm ci && npm test -- --watchAll=false
    
    - name: Security Audit
      run: |
        cargo audit
        cd frontend && npm audit --audit-level moderate

  build:
    needs: test
    runs-on: ubuntu-latest
    strategy:
      matrix:
        target: 
          - x86_64-unknown-linux-gnu
          - aarch64-unknown-linux-gnu
          - x86_64-apple-darwin
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Install Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
        target: ${{ matrix.target }}
    
    - name: Build Backend
      run: cargo build --release --target ${{ matrix.target }}
    
    - name: Build Frontend
      run: |
        cd frontend
        npm ci
        npm run build
        tar -czf build.tar.gz build/
    
    - name: Upload Artifacts
      uses: actions/upload-artifact@v3
      with:
        name: keep-box-${{ matrix.target }}
        path: |
          target/${{ matrix.target }}/release/keep-box
          frontend/build.tar.gz

  docker:
    needs: test
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v3
    
    - name: Set up Docker Buildx
      uses: docker/setup-buildx-action@v2
    
    - name: Login to DockerHub
      uses: docker/login-action@v2
      with:
        username: ${{ secrets.DOCKERHUB_USERNAME }}
        password: ${{ secrets.DOCKERHUB_TOKEN }}
    
    - name: Extract Version
      id: version
      run: echo "VERSION=${GITHUB_REF#refs/tags/}" >> $GITHUB_OUTPUT
    
    - name: Build and Push
      uses: docker/build-push-action@v4
      with:
        push: true
        tags: |
          keepbox/keep-box:${{ steps.version.outputs.VERSION }}
          keepbox/keep-box:latest
        platforms: linux/amd64,linux/arm64

  release:
    needs: [build, docker]
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v3
      with:
        fetch-depth: 0
    
    - name: Download Artifacts
      uses: actions/download-artifact@v3
    
    - name: Generate Changelog
      id: changelog
      run: |
        # Extract changes since last tag
        LAST_TAG=$(git describe --tags --abbrev=0 HEAD^)
        CHANGELOG=$(git log ${LAST_TAG}..HEAD --pretty=format:"- %s (%h)" --no-merges)
        echo "CHANGELOG<<EOF" >> $GITHUB_OUTPUT
        echo "$CHANGELOG" >> $GITHUB_OUTPUT
        echo "EOF" >> $GITHUB_OUTPUT
    
    - name: Create Release
      uses: actions/create-release@v1
      env:
        GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
      with:
        tag_name: ${{ github.ref }}
        release_name: Keep Box ${{ github.ref }}
        body: |
          ## What's Changed
          ${{ steps.changelog.outputs.CHANGELOG }}
          
          ## Installation
          ```bash
          # Download binary
          wget https://github.com/keep-box/keep-box/releases/download/${{ github.ref }}/keep-box-x86_64-unknown-linux-gnu
          
          # Or use Docker
          docker pull keepbox/keep-box:${{ github.ref }}
          ```
        draft: false
        prerelease: false
    
    - name: Upload Release Assets
      run: |
        for asset in keep-box-*/keep-box*; do
          gh release upload ${{ github.ref }} "$asset"
        done
      env:
        GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}

  deploy-staging:
    needs: docker
    runs-on: ubuntu-latest
    environment: staging
    steps:
    - name: Deploy to Staging
      run: |
        # 更新staging环境
        kubectl set image deployment/keep-box keep-box=keepbox/keep-box:${{ github.ref }} -n staging
        kubectl rollout status deployment/keep-box -n staging
    
    - name: Run Smoke Tests
      run: |
        # 基础功能验证
        curl -f https://staging.keepbox.space/health || exit 1
        curl -f https://staging.keepbox.space/api/version || exit 1

  deploy-production:
    needs: deploy-staging
    runs-on: ubuntu-latest
    environment: production
    if: startsWith(github.ref, 'refs/tags/v') && !contains(github.ref, 'beta') && !contains(github.ref, 'alpha')
    steps:
    - name: Deploy to Production
      run: |
        # Blue-Green部署策略
        ./scripts/blue-green-deploy.sh ${{ github.ref }}
    
    - name: Health Check
      run: |
        # 生产环境健康检查
        ./scripts/production-health-check.sh
    
    - name: Rollback on Failure
      if: failure()
      run: |
        ./scripts/rollback-deployment.sh
```

### 🔄 回滚策略
```bash
#!/bin/bash
# rollback.sh - 版本回滚脚本

PREVIOUS_VERSION=$1

if [ -z "$PREVIOUS_VERSION" ]; then
    echo "获取最近的稳定版本..."
    PREVIOUS_VERSION=$(git tag --sort=-version:refname | grep -v "$(git describe --tags --abbrev=0)" | head -1)
fi

echo "🔄 Rolling back to version: $PREVIOUS_VERSION"

# 1. 数据库回滚 (如果需要)
echo "📊 Checking database migrations..."
./scripts/db-rollback-check.sh $PREVIOUS_VERSION

# 2. 应用回滚
echo "🚀 Rolling back application..."
kubectl set image deployment/keep-box keep-box=keepbox/keep-box:$PREVIOUS_VERSION -n production
kubectl rollout status deployment/keep-box -n production

# 3. 验证回滚
echo "✅ Verifying rollback..."
./scripts/production-health-check.sh

# 4. 通知团队
echo "📢 Notifying team..."
./scripts/notify-rollback.sh $PREVIOUS_VERSION

echo "✅ Rollback completed successfully."
```

---

## 📊 发布质量度量

### 📈 关键指标监控
```yaml
# monitoring/release-metrics.yml
apiVersion: v1
kind: ConfigMap
metadata:
  name: release-metrics
data:
  queries: |
    # 部署成功率
    deployment_success_rate = (
      sum(rate(deployments_total{status="success"}[7d])) /
      sum(rate(deployments_total[7d]))
    ) * 100
    
    # 回滚频率
    rollback_frequency = rate(deployments_total{status="rollback"}[30d])
    
    # 发布周期时间
    release_cycle_time = histogram_quantile(0.95, 
      rate(release_duration_seconds_bucket[30d])
    )
    
    # 缺陷逃逸率
    defect_escape_rate = (
      sum(rate(bugs_found_production[7d])) /
      sum(rate(releases_total[7d]))
    )
```

### 🎯 质量门禁自动化
```python
# scripts/quality-gates.py
import subprocess
import sys

def check_test_coverage():
    """检查测试覆盖率"""
    result = subprocess.run(['cargo', 'tarpaulin', '--out', 'json'], 
                          capture_output=True, text=True)
    coverage = json.loads(result.stdout)['files']
    total_coverage = sum(f['coverage'] for f in coverage) / len(coverage)
    
    if total_coverage < 80.0:
        print(f"❌ Test coverage {total_coverage:.1f}% below threshold (80%)")
        return False
    
    print(f"✅ Test coverage {total_coverage:.1f}% meets threshold")
    return True

def check_performance_regression():
    """检查性能回归"""
    result = subprocess.run(['cargo', 'bench'], capture_output=True, text=True)
    
    # 解析基准测试结果，对比历史数据
    # 实现细节省略...
    
    return True

def check_security_vulnerabilities():
    """检查安全漏洞"""
    result = subprocess.run(['cargo', 'audit'], capture_output=True, text=True)
    
    if result.returncode != 0:
        print("❌ Security vulnerabilities found")
        print(result.stdout)
        return False
    
    print("✅ No security vulnerabilities found")
    return True

def main():
    checks = [
        check_test_coverage,
        check_performance_regression, 
        check_security_vulnerabilities,
    ]
    
    failed_checks = []
    for check in checks:
        if not check():
            failed_checks.append(check.__name__)
    
    if failed_checks:
        print(f"❌ Quality gates failed: {', '.join(failed_checks)}")
        sys.exit(1)
    
    print("✅ All quality gates passed")

if __name__ == "__main__":
    main()
```

---

## 📝 发布文档模板

### 🎉 Release Notes 模板
```markdown
# Keep Box v1.1.0 Release Notes

## 🚀 What's New

### ✨ New Features
- **Space Management System**: Create and manage collaborative spaces with custom or random domains
- **Real-time User Sessions**: Track active users in each space with live updates
- **WebSocket Communication**: Foundation for real-time collaboration features

### 🔧 Improvements  
- Enhanced file upload performance by 30%
- Improved mobile responsiveness for space creation flow
- Better error handling for network connectivity issues

### 🐛 Bug Fixes
- Fixed memory leak in WebSocket connection pool
- Resolved CORS issues with frontend development server
- Fixed edge case in domain validation logic

## 📊 Technical Changes

### Backend
- Added `spaces` and `user_sessions` database tables
- Implemented WebSocket server with actix-web-actors
- New API endpoints: `/api/spaces/*`

### Frontend
- New components: `SpaceCreator`, `SpaceJoiner`, `UserList`
- Zustand store for space state management
- WebSocket integration with automatic reconnection

### Infrastructure
- Updated Docker images with optimized layer caching
- New CI/CD pipeline for automated testing
- Enhanced monitoring with Prometheus metrics

## 🔄 Migration Guide

### Database Migration
```sql
-- Run these commands to upgrade your database
ALTER TABLE pastes ADD COLUMN space_id VARCHAR(255);
CREATE TABLE spaces (...);
CREATE TABLE user_sessions (...);
```

### Configuration Updates
```toml
# Add to your config.toml
[websocket]
max_connections = 1000
heartbeat_interval = 30

[spaces]
default_expiry_days = 7
max_users_free = 5
```

## 📈 Performance & Metrics

- **API Response Time**: Improved by 25% (avg 120ms → 90ms)
- **WebSocket Latency**: <50ms for 95% of messages
- **Memory Usage**: Reduced by 15% through optimization
- **Test Coverage**: Increased to 82% (was 76%)

## 🔒 Security Updates

- Enhanced domain validation to prevent injection attacks
- Added rate limiting for space creation (5 per minute per IP)
- Improved session token generation with crypto-secure randomness

## 🚨 Breaking Changes

### ⚠️ For API Users
- Old `/api/upload` endpoint now requires `space_id` parameter
- Response format changed for `/api/files/list` endpoint

### Migration Steps
```javascript
// Before
const response = await fetch('/api/upload', {
  method: 'POST',
  body: formData
});

// After  
const response = await fetch(`/api/spaces/${spaceId}/upload`, {
  method: 'POST', 
  body: formData
});
```

## 📚 Documentation

- [API Documentation](./docs/api-v1.1.md)
- [Deployment Guide](./QUICKSTART.md)  
- [Development Setup](./CLAUDE.md)
- [Migration Guide](./docs/migration-v1.1.md)

## 🙏 Contributors

Thanks to all contributors who made this release possible:
- @alice - Space management system implementation
- @bob - WebSocket infrastructure
- @charlie - Frontend UI/UX improvements
- @diana - Testing and QA

## 📞 Support

If you encounter any issues:
- 🐛 [Report bugs](https://github.com/keep-box/keep-box/issues)
- 💬 [Join discussions](https://github.com/keep-box/keep-box/discussions)  
- 📧 Email: support@keepbox.space

---

**Full Changelog**: [v1.0.0...v1.1.0](https://github.com/keep-box/keep-box/compare/v1.0.0...v1.1.0)
```

---

通过这套完整的版本控制和发布流程，Keep Box 将建立起规范、高效、可靠的交付体系! 🎯