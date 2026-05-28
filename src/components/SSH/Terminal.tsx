import React, { useEffect, useRef, useCallback } from "react";
import { useParams } from "react-router-dom";
import { Terminal as XTerm } from "xterm";
import { FitAddon } from "xterm-addon-fit";
import { WebLinksAddon } from "xterm-addon-web-links";
import { useSshStore } from "@/stores/sshStore";
import { invoke } from "@tauri-apps/api/core";
import "xterm/css/xterm.css";

const TerminalPage: React.FC = () => {
  const { connectionId } = useParams<{ connectionId: string }>();
  const terminalRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<XTerm | null>(null);
  const channelRef = useRef<string | null>(null);
  const { openShell, shellWrite, shellRead, activeConnectionId } = useSshStore();

  useEffect(() => {
    if (!connectionId || !terminalRef.current) return;

    const term = new XTerm({
      cursorBlink: true,
      fontSize: 14,
      fontFamily: "Consolas, 'Courier New', monospace",
      theme: {
        background: "#1a1b26",
        foreground: "#a9b1d6",
        cursor: "#c0caf5",
        black: "#32344a",
        red: "#f7768e",
        green: "#9ece6a",
        yellow: "#e0af68",
        blue: "#7aa2f7",
        magenta: "#ad8ee6",
        cyan: "#449dab",
        white: "#787c99",
      },
    });
    const fitAddon = new FitAddon();
    const webLinksAddon = new WebLinksAddon();

    term.loadAddon(fitAddon);
    term.loadAddon(webLinksAddon);
    term.open(terminalRef.current);
    fitAddon.fit();
    termRef.current = term;

    const initShell = async () => {
      try {
        const chId = await openShell(connectionId);
        channelRef.current = chId;

        term.onData((data) => {
          shellWrite(chId, data).catch(console.error);
        });

        const readLoop = setInterval(async () => {
          try {
            const output = await shellRead(chId);
            if (output) {
              term.write(output);
            }
          } catch (e) {
            clearInterval(readLoop);
          }
        }, 100);

        term.onResize(({ cols, rows }) => {
          invoke("ssh_shell_resize", { channelId: chId, cols, rows }).catch(console.error);
        });

        return () => clearInterval(readLoop);
      } catch (e) {
        term.writeln(`\r\n\x1b[31m连接Shell失败: ${e}\x1b[0m`);
      }
    };

    initShell();

    const handleResize = () => fitAddon.fit();
    window.addEventListener("resize", handleResize);

    return () => {
      window.removeEventListener("resize", handleResize);
      term.dispose();
    };
  }, [connectionId]);

  return (
    <div className="terminal-container">
      <div className="terminal-header">
        <span className="terminal-title">SSH Terminal</span>
        <span className="terminal-conn">{connectionId}</span>
      </div>
      <div ref={terminalRef} className="terminal-body" />
    </div>
  );
};

export default TerminalPage;
