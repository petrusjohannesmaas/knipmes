// The debug build the e2e run drives.
export const APP_BINARY = './src-tauri/target/debug/knipmes';
// A port of its own, so a run never collides with another Tauri project's
// embedded WebDriver server (the service's default is 4445).
export const EMBEDDED_PORT = 4661;
