/**
 * CC_tools 自动部署脚本
 * 用法: node scripts/deploy.js --config <配置名称> [--local <路径>] [--remote <路径>] [--connection <连接ID>]
 * 
 * 通过 Tauri 的 shell 插件调用此脚本实现自动传包到服务器
 */

const fs = require("fs");
const path = require("path");
const { execSync } = require("child_process");

function parseArgs() {
  const args = process.argv.slice(2);
  const options = {};
  for (let i = 0; i < args.length; i++) {
    if (args[i].startsWith("--")) {
      const key = args[i].replace("--", "");
      const value = args[i + 1] && !args[i + 1].startsWith("--") ? args[i + 1] : "true";
      options[key] = value;
      if (value !== "true") i++;
    }
  }
  return options;
}

function createPackage(localPath, excludePatterns) {
  const tmpDir = process.env.TEMP || "/tmp";
  const timestamp = Date.now();
  const packageName = `cc_deploy_${timestamp}.tar.gz`;
  const packagePath = path.join(tmpDir, packageName);

  const excludes = Array.from(excludePatterns || [])
    .map((p) => `--exclude="${p}"`)
    .join(" ");

  console.log(`[CC_tools] 打包中: ${localPath}`);
  console.log(`[CC_tools] 排除模式: ${excludePatterns?.join(", ") || "无"}`);

  const projectDir = path.resolve(localPath);
  const parentDir = path.dirname(projectDir);
  const basename = path.basename(projectDir);

  const cmd = `cd "${parentDir}" && tar czf "${packagePath}" ${excludes} "${basename}"`;
  execSync(cmd, { stdio: "inherit" });

  const stats = fs.statSync(packagePath);
  console.log(`[CC_tools] 打包完成: ${(stats.size / 1024 / 1024).toFixed(2)} MB`);
  console.log(`[CC_tools] 包路径: ${packagePath}`);

  return packagePath;
}

function main() {
  const options = parseArgs();

  if (options.local) {
    const packagePath = createPackage(
      options.local,
      (options.exclude || "node_modules,.git,__pycache__,dist,.env").split(",")
    );

    console.log(`\n[CC_tools] ========================================`);
    console.log(`[CC_tools] 部署包已生成:`);
    console.log(`[CC_tools]   本地: ${packagePath}`);
    if (options.remote) {
      console.log(`[CC_tools]   目标: ${options.remote}`);
    }
    console.log(`[CC_tools] ========================================`);
    console.log(`[CC_tools] 请在 CC_tools 客户端中使用 SFTP 上传此包`);
    console.log(`[CC_tools] 或在连接的服务器上执行:`);
    console.log(`[CC_tools]   cd /path/to/target && tar xzf ${path.basename(packagePath)}`);
  } else {
    console.log("CC_tools Deploy Script v1.0.0");
    console.log("用法: node scripts/deploy.js --local <本地项目路径>");
    console.log("选项:");
    console.log("  --local <路径>          本地项目根目录");
    console.log("  --remote <路径>         远程目标路径");
    console.log("  --exclude <模式列表>    排除模式(逗号分隔)");
    console.log("  --connection <ID>       SSH连接ID");
  }
}

main();
