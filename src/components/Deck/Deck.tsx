import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Game } from "../../types/game";

interface DeckProps {
    game: Game;
}

interface Stats {
    pass: number;
    fail: number;
    skip: number;
}

export function Deck({ game }: DeckProps) {
    const [currentCode, setCurrentCode] = useState<string | null>(null);
    const [stats, setStats] = useState<Stats>({ pass: 0, fail: 0, skip: 0 });
    const [isCopied, setIsCopied] = useState(false);

    const refreshData = async () => {
        try {
            const code = await invoke<string | null>("get_current_code");
            const statsData = await invoke<Stats>("get_session_stats");
            setCurrentCode(code);
            setStats(statsData);
            if (code) {
                setIsCopied(true);
                setTimeout(() => setIsCopied(false), 2000);
            }
        } catch (err) {
            console.error("Failed to refresh deck data:", err);
        }
    };

    useEffect(() => {
        refreshData();

        // Listen for shortcut-triggered updates
        const unlisten = listen("code-updated", (event: any) => {
            console.log("Code updated via shortcut:", event.payload.code);
            setCurrentCode(event.payload.code);
            setIsCopied(true);
            setTimeout(() => setIsCopied(false), 2000);
            // Refresh stats too
            invoke<Stats>("get_session_stats").then(setStats);
        });

        return () => {
            unlisten.then(fn => fn());
        };
    }, []);

    return (
        <div className="max-w-xl mx-auto mt-10 space-y-8">
            <div className="text-center space-y-2">
                <h2 className="text-3xl font-bold text-white">{game.name}</h2>
                <div className="flex justify-center gap-2">
                    <span className="bg-blue-900/40 text-blue-400 text-[10px] font-bold px-2 py-0.5 rounded uppercase border border-blue-500/20">
                        Policy: {game.normalization_policy.replace('_', ' ')}
                    </span>
                    <p className="text-gray-400 text-sm">Press hotkeys to record results</p>
                </div>
            </div>

            {/* Current Code Card */}
            <div className="bg-gray-800 border-2 border-blue-500/30 rounded-2xl p-10 flex flex-col items-center gap-6 shadow-2xl shadow-blue-500/10 relative overflow-hidden">
                <div className="text-xs font-bold text-blue-400 tracking-widest uppercase">Current Best Code</div>

                {currentCode ? (
                    <div className="text-5xl font-mono font-black text-white tracking-widest select-all">
                        {currentCode}
                    </div>
                ) : (
                    <div className="text-xl text-gray-500 italic">No more codes available</div>
                )}

                <div className={`text-sm font-medium transition-all ${isCopied ? 'text-green-400 opacity-100' : 'text-gray-500 opacity-0'}`}>
                    ✓ Auto-copied to clipboard
                </div>

                {/* Hotkey Guide */}
                <div className="grid grid-cols-2 gap-4 w-full pt-6 border-t border-gray-700/50">
                    <div className="flex items-center gap-3">
                        <span className="bg-gray-700 px-2 py-1 rounded text-xs font-mono text-gray-300">Ctrl+Shift+↑</span>
                        <span className="text-xs text-gray-400">Mark PASS</span>
                    </div>
                    <div className="flex items-center gap-3">
                        <span className="bg-gray-700 px-2 py-1 rounded text-xs font-mono text-gray-300">Ctrl+Shift+↓</span>
                        <span className="text-xs text-gray-400">Mark FAIL</span>
                    </div>
                </div>
            </div>

            {/* Stats Bar */}
            <div className="flex justify-center gap-10 bg-gray-900/50 p-4 rounded-xl border border-gray-800">
                <div className="text-center">
                    <div className="text-2xl font-bold text-green-500">{stats.pass}</div>
                    <div className="text-[10px] text-gray-500 uppercase tracking-wider">Passed</div>
                </div>
                <div className="text-center border-x border-gray-800 px-10">
                    <div className="text-2xl font-bold text-red-500">{stats.fail}</div>
                    <div className="text-[10px] text-gray-500 uppercase tracking-wider">Failed</div>
                </div>
                <div className="text-center">
                    <div className="text-2xl font-bold text-gray-400">{stats.skip}</div>
                    <div className="text-[10px] text-gray-500 uppercase tracking-wider">Skipped</div>
                </div>
            </div>
        </div>
    );
}
