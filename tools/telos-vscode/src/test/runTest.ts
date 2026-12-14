import * as fs from 'fs';
import * as os from 'os';
import * as path from 'path';
import { createHash } from 'crypto';

import { runTests } from '@vscode/test-electron';

async function main() {
	try {
		// The folder containing the Extension Manifest package.json
		// Passed to `--extensionDevelopmentPath`
		const extensionDevelopmentPath = path.resolve(__dirname, '../../');

		// The path to test runner
		// Passed to --extensionTestsPath
		const extensionTestsPath = path.resolve(__dirname, './suite/index');
		const serverOverride = process.env.TELOS_TEST_LSP_PATH?.trim();
		if (serverOverride && !path.isAbsolute(serverOverride)) {
			throw new Error('TELOS_TEST_LSP_PATH must be an absolute path');
		}

		const serverPath = serverOverride
			? path.resolve(serverOverride)
			: path.resolve(extensionDevelopmentPath, '../../target/release', process.platform === 'win32' ? 'telos-lsp.exe' : 'telos-lsp');
		const serverStat = fs.statSync(serverPath, { throwIfNoEntry: false });
		if (!serverStat?.isFile()) {
			throw new Error(`Test telos-lsp executable does not exist: ${serverPath}`);
		}
		fs.accessSync(serverPath, fs.constants.X_OK);

		const serverSha256 = createHash('sha256').update(fs.readFileSync(serverPath)).digest('hex');
		const requestedSha256 = process.env.TELOS_TEST_LSP_SHA256?.trim().toLowerCase();
		if (serverOverride && !requestedSha256) {
			throw new Error('TELOS_TEST_LSP_SHA256 is required when TELOS_TEST_LSP_PATH is set');
		}
		if (requestedSha256 && !/^[0-9a-f]{64}$/.test(requestedSha256)) {
			throw new Error('TELOS_TEST_LSP_SHA256 must contain 64 hexadecimal characters');
		}
		if (requestedSha256 && serverSha256 !== requestedSha256) {
			throw new Error(`Test telos-lsp SHA-256 mismatch for ${serverPath}: expected ${requestedSha256}, found ${serverSha256}`);
		}

		const pinnedServerEnv = {
			TELOS_TEST_LSP_PATH: serverPath,
			TELOS_TEST_LSP_SHA256: requestedSha256 ?? serverSha256,
			TELOS_TEST_LSP_TRACE: '1',
		};
		const vscodeVersion = process.env.TELOS_TEST_VSCODE_VERSION?.trim();

		// Exercise the real workspace module/semantic pipeline rather than
		// an unrelated loose-file path. The direct LSP harness also provides
		// a workspace root and a package manifest to the server.
		const tempRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'tv-'));
		const projectDir = path.join(tempRoot, 'p');
		const userDataDir = path.join(tempRoot, 'd');
		fs.mkdirSync(projectDir);
		const userSettingsDir = path.join(userDataDir, 'User');
		fs.mkdirSync(userSettingsDir, { recursive: true });
		fs.writeFileSync(path.join(projectDir, '.telos'), '');
		fs.writeFileSync(
			path.join(userSettingsDir, 'settings.json'),
			JSON.stringify({
				'telos.lsp.serverPath': serverPath,
				'telos.lsp.enabled': true,
				'telos.inlayHints.types': 'stable',
				'telos.inlayHints.suppressObvious': true,
				'editor.inlayHints.enabled': 'on',
			}, null, 2),
		);

		// macOS limits the IPC socket path to 103 characters. Worktrees can be
		// nested deeply enough that the runner's default user-data directory
		// exceeds that limit before any extension test starts. A fresh profile
		// also prevents settings and caches from leaking between measurements.
		try {
			await runTests({
				extensionDevelopmentPath,
				extensionTestsPath,
				launchArgs: [projectDir, `--user-data-dir=${userDataDir}`],
				extensionTestsEnv: pinnedServerEnv,
				...(vscodeVersion ? { version: vscodeVersion } : {}),
			});
		} finally {
			fs.rmSync(tempRoot, { recursive: true, force: true });
		}
	} catch (err) {
		console.error('Failed to run tests', err);
		process.exit(1);
	}
}

main();
