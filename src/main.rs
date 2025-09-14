use axum::{
    response::Html,
    routing::get,
    Router,
};
use tower_http::services::ServeDir;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    // Build our application with routes
    let app = Router::new()
        .route("/", get(hello_world))
        .route("/api/hello", get(hello_api))
        .route("/status", get(system_status))
        // Serve static files
        .nest_service("/static", ServeDir::new("static"));

    // For Raspberry Pi, bind to all interfaces (0.0.0.0) so it's accessible from other devices
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    
    println!("🚀 Raspberry Pi Web Server running on http://0.0.0.0:3000");
    println!("📄 Main page: http://0.0.0.0:3000");
    println!("🔧 API endpoint: http://0.0.0.0:3000/api/hello");
    println!("📊 System status: http://0.0.0.0:3000/status");
    println!("Access from other devices using your Raspberry Pi's IP address");
    
    axum::serve(listener, app).await.unwrap();
}

// Hello World HTML page with Korean support
async fn hello_world() -> Html<&'static str> {
    Html(r#"
    <!DOCTYPE html>
    <html lang="ko">
    <head>
        <meta charset="UTF-8">
        <meta name="viewport" content="width=device-width, initial-scale=1.0">
        <title>Hello World - Raspberry Pi</title>
        <style>
            body {
                font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
                background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
                margin: 0;
                padding: 0;
                height: 100vh;
                display: flex;
                justify-content: center;
                align-items: center;
                color: white;
            }
            .container {
                text-align: center;
                background: rgba(255, 255, 255, 0.1);
                backdrop-filter: blur(10px);
                border-radius: 20px;
                padding: 40px;
                box-shadow: 0 8px 32px 0 rgba(31, 38, 135, 0.37);
                border: 1px solid rgba(255, 255, 255, 0.18);
                max-width: 700px;
                margin: 20px;
            }
            h1 {
                font-size: 3.5em;
                margin-bottom: 20px;
                text-shadow: 2px 2px 4px rgba(0,0,0,0.3);
                animation: fadeInUp 1s ease-out;
            }
            .subtitle {
                font-size: 1.3em;
                margin-bottom: 30px;
                opacity: 0.9;
                animation: fadeInUp 1s ease-out 0.3s both;
            }
            .info-card {
                background: rgba(255, 255, 255, 0.1);
                border-radius: 15px;
                padding: 25px;
                margin: 20px 0;
                animation: fadeInUp 1s ease-out 0.6s both;
            }
            .api-button {
                display: inline-block;
                background: rgba(255, 255, 255, 0.2);
                color: white;
                text-decoration: none;
                padding: 15px 30px;
                border-radius: 25px;
                border: 2px solid rgba(255, 255, 255, 0.3);
                transition: all 0.3s ease;
                margin: 10px;
                font-weight: bold;
                animation: fadeInUp 1s ease-out 0.9s both;
            }
            .api-button:hover {
                background: rgba(255, 255, 255, 0.3);
                transform: translateY(-2px);
                box-shadow: 0 4px 12px rgba(0,0,0,0.2);
            }
            @keyframes fadeInUp {
                from {
                    opacity: 0;
                    transform: translateY(30px);
                }
                to {
                    opacity: 1;
                    transform: translateY(0);
                }
            }
            .raspberry-icon {
                font-size: 5em;
                margin-bottom: 20px;
                animation: bounce 2s infinite;
            }
            @keyframes bounce {
                0%, 20%, 50%, 80%, 100% {
                    transform: translateY(0);
                }
                40% {
                    transform: translateY(-10px);
                }
                60% {
                    transform: translateY(-5px);
                }
            }
            .system-info {
                display: grid;
                grid-template-columns: 1fr 1fr;
                gap: 20px;
                margin-top: 20px;
            }
            .info-item {
                background: rgba(255, 255, 255, 0.05);
                padding: 15px;
                border-radius: 10px;
                border: 1px solid rgba(255, 255, 255, 0.1);
            }
            .info-label {
                font-size: 0.9em;
                opacity: 0.8;
                margin-bottom: 5px;
            }
            .info-value {
                font-size: 1.1em;
                font-weight: bold;
            }
            @media (max-width: 600px) {
                .system-info {
                    grid-template-columns: 1fr;
                }
                h1 {
                    font-size: 2.5em;
                }
                .container {
                    padding: 20px;
                }
            }
        </style>
    </head>
    <body>
        <div class="container">
            <div class="raspberry-icon">🍇</div>
            <h1>Hello World!</h1>
            <div class="subtitle">
                안녕하세요! 라즈베리파이에서 실행되는 Rust 웹 서버입니다.
            </div>
            
            <div class="info-card">
                <h3>🦀 Rust Web Server</h3>
                <p>이 웹페이지는 Rust와 Axum 프레임워크로 만들어졌습니다.</p>
                <p>라즈베리파이에서 크로스컴파일된 바이너리로 실행됩니다.</p>
            </div>
            
            <div class="system-info">
                <div class="info-item">
                    <div class="info-label">현재 시간</div>
                    <div class="info-value" id="time"></div>
                </div>
                <div class="info-item">
                    <div class="info-label">서버 상태</div>
                    <div class="info-value">🟢 정상 가동</div>
                </div>
                <div class="info-item">
                    <div class="info-label">포트</div>
                    <div class="info-value">3000</div>
                </div>
                <div class="info-item">
                    <div class="info-label">프레임워크</div>
                    <div class="info-value">Axum + Tokio</div>
                </div>
            </div>
            
            <div style="margin-top: 30px;">
                <a href="/api/hello" class="api-button">API 테스트</a>
                <a href="/status" class="api-button">시스템 상태</a>
            </div>
        </div>
        
        <script>
            function updateTime() {
                const now = new Date();
                document.getElementById('time').textContent = now.toLocaleString('ko-KR');
            }
            updateTime();
            setInterval(updateTime, 1000);
        </script>
    </body>
    </html>
    "#)
}

// Simple API endpoint returning JSON
async fn hello_api() -> &'static str {
    r#"{
  "message": "Hello from Raspberry Pi!",
  "status": "success",
  "server": "Rust Axum",
  "timestamp": "2024-01-01T00:00:00Z",
  "korean_message": "라즈베리파이에서 안녕하세요!",
  "project": "rs_raspi_web"
}"#
}

// System status endpoint
async fn system_status() -> Html<&'static str> {
    Html(r#"
    <!DOCTYPE html>
    <html lang="ko">
    <head>
        <meta charset="UTF-8">
        <meta name="viewport" content="width=device-width, initial-scale=1.0">
        <title>System Status - Raspberry Pi</title>
        <style>
            body {
                font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
                background: linear-gradient(135deg, #2c3e50 0%, #3498db 100%);
                margin: 0;
                padding: 20px;
                color: white;
                min-height: 100vh;
            }
            .container {
                max-width: 1000px;
                margin: 0 auto;
                background: rgba(255, 255, 255, 0.1);
                backdrop-filter: blur(10px);
                border-radius: 20px;
                padding: 30px;
                box-shadow: 0 8px 32px 0 rgba(31, 38, 135, 0.37);
                border: 1px solid rgba(255, 255, 255, 0.18);
            }
            h1 {
                text-align: center;
                margin-bottom: 40px;
                font-size: 2.5em;
                text-shadow: 2px 2px 4px rgba(0,0,0,0.3);
            }
            .status-grid {
                display: grid;
                grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
                gap: 20px;
                margin-bottom: 30px;
            }
            .status-card {
                background: rgba(255, 255, 255, 0.1);
                border-radius: 15px;
                padding: 20px;
                border: 1px solid rgba(255, 255, 255, 0.2);
            }
            .status-card h3 {
                margin-top: 0;
                color: #ecf0f1;
                border-bottom: 2px solid rgba(255, 255, 255, 0.2);
                padding-bottom: 10px;
            }
            .status-item {
                display: flex;
                justify-content: space-between;
                align-items: center;
                margin: 15px 0;
                padding: 10px;
                background: rgba(255, 255, 255, 0.05);
                border-radius: 8px;
            }
            .status-value {
                font-weight: bold;
                color: #2ecc71;
            }
            .home-button {
                display: inline-block;
                background: rgba(255, 255, 255, 0.2);
                color: white;
                text-decoration: none;
                padding: 12px 24px;
                border-radius: 25px;
                border: 2px solid rgba(255, 255, 255, 0.3);
                transition: all 0.3s ease;
                margin: 10px;
                text-align: center;
            }
            .home-button:hover {
                background: rgba(255, 255, 255, 0.3);
                transform: translateY(-2px);
            }
        </style>
    </head>
    <body>
        <div class="container">
            <h1>📊 시스템 상태 - rs_raspi_web</h1>
            
            <div class="status-grid">
                <div class="status-card">
                    <h3>💻 서버 정보</h3>
                    <div class="status-item">
                        <span>프로젝트:</span>
                        <span class="status-value">rs_raspi_web</span>
                    </div>
                    <div class="status-item">
                        <span>서버 상태:</span>
                        <span class="status-value">🟢 정상 가동</span>
                    </div>
                    <div class="status-item">
                        <span>포트:</span>
                        <span class="status-value">3000</span>
                    </div>
                    <div class="status-item">
                        <span>업타임:</span>
                        <span class="status-value" id="uptime">계산 중...</span>
                    </div>
                </div>
                
                <div class="status-card">
                    <h3>🦀 Rust 정보</h3>
                    <div class="status-item">
                        <span>런타임:</span>
                        <span class="status-value">Tokio</span>
                    </div>
                    <div class="status-item">
                        <span>웹 프레임워크:</span>
                        <span class="status-value">Axum 0.8.4</span>
                    </div>
                    <div class="status-item">
                        <span>비동기 모델:</span>
                        <span class="status-value">활성화</span>
                    </div>
                    <div class="status-item">
                        <span>메모리 사용량:</span>
                        <span class="status-value">매우 낮음</span>
                    </div>
                </div>
                
                <div class="status-card">
                    <h3>🍇 라즈베리파이</h3>
                    <div class="status-item">
                        <span>아키텍처:</span>
                        <span class="status-value">ARM64</span>
                    </div>
                    <div class="status-item">
                        <span>네트워크:</span>
                        <span class="status-value">연결됨</span>
                    </div>
                    <div class="status-item">
                        <span>접근 가능:</span>
                        <span class="status-value">0.0.0.0:3000</span>
                    </div>
                    <div class="status-item">
                        <span>크로스컴파일:</span>
                        <span class="status-value">지원됨</span>
                    </div>
                </div>
                
                <div class="status-card">
                    <h3>🔗 API 엔드포인트</h3>
                    <div class="status-item">
                        <span>/ (Home):</span>
                        <span class="status-value">활성</span>
                    </div>
                    <div class="status-item">
                        <span>/api/hello:</span>
                        <span class="status-value">활성</span>
                    </div>
                    <div class="status-item">
                        <span>/status:</span>
                        <span class="status-value">활성</span>
                    </div>
                    <div class="status-item">
                        <span>/static/*:</span>
                        <span class="status-value">활성</span>
                    </div>
                </div>
            </div>
            
            <div style="text-align: center;">
                <a href="/" class="home-button">🏠 홈으로 돌아가기</a>
                <a href="/api/hello" class="home-button">🔧 API 테스트</a>
            </div>
        </div>
        
        <script>
            let startTime = Date.now();
            function updateUptime() {
                const now = Date.now();
                const uptime = Math.floor((now - startTime) / 1000);
                const hours = Math.floor(uptime / 3600);
                const minutes = Math.floor((uptime % 3600) / 60);
                const seconds = uptime % 60;
                
                document.getElementById('uptime').textContent = 
                    `${hours}시간 ${minutes}분 ${seconds}초`;
            }
            
            updateUptime();
            setInterval(updateUptime, 1000);
        </script>
    </body>
    </html>
    "#)
}
