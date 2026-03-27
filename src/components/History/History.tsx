import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface Attempt {
    id: number;
    game_name: string;
    raw_code: string;
    outcome: string;
    timestamp: string;
}

export function History() {
    const [history, setHistory] = useState<Attempt[]>([]);
    const [loading, setLoading] = useState(true);

    useEffect(() => {
        async function loadHistory() {
            try {
                const data = await invoke<Attempt[]>("get_attempt_history");
                setHistory(data);
            } catch (err) {
                console.error("Failed to load history:", err);
            } finally {
                setLoading(false);
            }
        }
        loadHistory();
    }, []);

    if (loading) return <div className="text-gray-400 text-center py-10">Loading history...</div>;

    return (
        <div className="max-w-4xl mx-auto mt-6 bg-gray-800/30 rounded-xl overflow-hidden border border-gray-800">
            <div className="p-4 border-b border-gray-800 bg-gray-800/50 flex justify-between items-center">
                <h3 className="font-bold text-gray-200">Attempt History (Last 50)</h3>
            </div>
            <div className="overflow-x-auto">
                <table className="w-full text-left text-sm">
                    <thead className="bg-gray-800/50 text-gray-400 uppercase text-[10px] tracking-widest">
                        <tr>
                            <th className="px-6 py-3">Timestamp</th>
                            <th className="px-6 py-3">Game</th>
                            <th className="px-6 py-3">Code</th>
                            <th className="px-6 py-3">Outcome</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-gray-800/50">
                        {history.length === 0 ? (
                            <tr>
                                <td colSpan={4} className="px-6 py-10 text-center text-gray-500 italic">No attempts recorded yet.</td>
                            </tr>
                        ) : history.map((item) => (
                            <tr key={item.id} className="hover:bg-gray-800/30 transition-colors">
                                <td className="px-6 py-4 text-gray-400 whitespace-nowrap">
                                    {new Date(item.timestamp).toLocaleString()}
                                </td>
                                <td className="px-6 py-4 font-semibold text-gray-200">{item.game_name}</td>
                                <td className="px-6 py-4 font-mono text-blue-400">{item.raw_code}</td>
                                <td className="px-6 py-4">
                                    <span className={`px-2 py-1 rounded text-[10px] font-bold uppercase ${item.outcome === 'PASS' ? 'bg-green-900/50 text-green-400 border border-green-800/50' :
                                            item.outcome === 'FAIL' ? 'bg-red-900/50 text-red-400 border border-red-800/50' :
                                                'bg-gray-700/50 text-gray-400 border border-gray-600/50'
                                        }`}>
                                        {item.outcome}
                                    </span>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </div>
    );
}
