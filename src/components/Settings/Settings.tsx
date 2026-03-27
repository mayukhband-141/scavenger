import { useEffect, useState } from "react";
import { LazyStore } from "@tauri-apps/plugin-store";

const store = new LazyStore("settings.json");

interface Hotkeys {
    pass: string;
    fail: string;
    skip: string;
    reset: string;
}

const DEFAULT_HOTKEYS: Hotkeys = {
    pass: "Ctrl+Shift+Up",
    fail: "Ctrl+Shift+Down",
    skip: "Ctrl+Shift+Right",
    reset: "Ctrl+Shift+Left"
};

export function Settings() {
    const [hotkeys, setHotkeys] = useState<Hotkeys>(DEFAULT_HOTKEYS);
    const [saving, setSaving] = useState(false);

    useEffect(() => {
        async function loadSettings() {
            const saved = await store.get<Hotkeys>("hotkeys");
            if (saved) {
                setHotkeys(saved);
            }
        }
        loadSettings();
    }, []);

    const handleSave = async () => {
        setSaving(true);
        try {
            await store.set("hotkeys", hotkeys);
            await store.save();
            alert("Settings saved! Please restart the app for hotkey changes to take effect.");
        } catch (err) {
            console.error("Failed to save settings:", err);
        } finally {
            setSaving(false);
        }
    };

    const updateHotkey = (key: keyof Hotkeys, value: string) => {
        setHotkeys(prev => ({ ...prev, [key]: value }));
    };

    return (
        <div className="max-w-2xl mx-auto mt-10 space-y-8 bg-gray-800/20 p-8 rounded-2xl border border-gray-800">
            <div className="space-y-1">
                <h2 className="text-2xl font-bold">Settings</h2>
                <p className="text-sm text-gray-500">Customize your Scavenger experience</p>
            </div>

            <div className="space-y-6">
                <div className="space-y-4">
                    <h3 className="text-xs font-bold text-blue-400 uppercase tracking-widest">Global Hotkeys</h3>

                    <div className="grid grid-cols-2 gap-6">
                        <div className="space-y-2">
                            <label className="text-xs text-gray-400">Pass (Worked)</label>
                            <input
                                type="text"
                                value={hotkeys.pass}
                                onChange={(e) => updateHotkey("pass", e.target.value)}
                                className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-2 text-sm font-mono focus:border-blue-500 outline-none"
                            />
                        </div>
                        <div className="space-y-2">
                            <label className="text-xs text-gray-400">Fail (Expired)</label>
                            <input
                                type="text"
                                value={hotkeys.fail}
                                onChange={(e) => updateHotkey("fail", e.target.value)}
                                className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-2 text-sm font-mono focus:border-blue-500 outline-none"
                            />
                        </div>
                        <div className="space-y-2">
                            <label className="text-xs text-gray-400">Skip</label>
                            <input
                                type="text"
                                value={hotkeys.skip}
                                onChange={(e) => updateHotkey("skip", e.target.value)}
                                className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-2 text-sm font-mono focus:border-blue-500 outline-none"
                            />
                        </div>
                        <div className="space-y-2">
                            <label className="text-xs text-gray-400">Reset (Re-copy)</label>
                            <input
                                type="text"
                                value={hotkeys.reset}
                                onChange={(e) => updateHotkey("reset", e.target.value)}
                                className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-2 text-sm font-mono focus:border-blue-500 outline-none"
                            />
                        </div>
                    </div>
                </div>

                <div className="pt-6 border-t border-gray-800 flex justify-end">
                    <button
                        onClick={handleSave}
                        disabled={saving}
                        className={`bg-blue-600 hover:bg-blue-500 text-white font-bold py-2 px-6 rounded-lg transition-all shadow-lg shadow-blue-900/20 ${saving ? 'opacity-50 cursor-not-allowed' : ''}`}
                    >
                        {saving ? "Saving..." : "Save Settings"}
                    </button>
                </div>
            </div>
        </div>
    );
}
