import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { GameGrid } from "./components/GameSelector/GameGrid";
import { Deck } from "./components/Deck/Deck";
import { History } from "./components/History/History";
import { Settings } from "./components/Settings/Settings";
import { Game } from "./types/game";

type ViewState = "GAME_SELECTION" | "SESSION";
type Tab = "DECK" | "HISTORY" | "SETTINGS";

function App() {
  const [view, setView] = useState<ViewState>("GAME_SELECTION");
  const [activeTab, setActiveTab] = useState<Tab>("DECK");
  const [selectedGame, setSelectedGame] = useState<Game | null>(null);

  const handleSelectGame = async (game: Game) => {
    try {
      await invoke("start_session", { gameId: game.id });
      setSelectedGame(game);
      setView("SESSION");
      setActiveTab("DECK");
    } catch (err) {
      console.error("Failed to start session:", err);
    }
  };

  const handleBack = () => {
    setSelectedGame(null);
    setView("GAME_SELECTION");
  };

  return (
    <main className="container mx-auto min-h-screen text-white flex flex-col bg-[#242424]">
      {/* Header */}
      <header className="p-4 border-b border-gray-800 flex items-center justify-between">
        <h1 className="text-xl font-bold tracking-tight text-blue-400">
          SCAVENGER <span className="text-xs text-gray-500 font-normal ml-2">v0.1</span>
        </h1>
        <div className="flex gap-4 items-center">
          {view === "SESSION" && (
            <div className="bg-gray-800 p-1 rounded-lg flex border border-gray-700">
              <button
                onClick={() => setActiveTab("DECK")}
                className={`px-4 py-1.5 text-xs font-bold rounded-md transition-all ${activeTab === "DECK" ? 'bg-blue-600 text-white shadow-lg shadow-blue-900/40' : 'text-gray-400 hover:text-gray-200'}`}
              >
                THE DECK
              </button>
              <button
                onClick={() => setActiveTab("HISTORY")}
                className={`px-4 py-1.5 text-xs font-bold rounded-md transition-all ${activeTab === "HISTORY" ? 'bg-blue-600 text-white shadow-lg shadow-blue-900/40' : 'text-gray-400 hover:text-gray-200'}`}
              >
                HISTORY
              </button>
              <button
                onClick={() => setActiveTab("SETTINGS")}
                className={`px-4 py-1.5 text-xs font-bold rounded-md transition-all ${activeTab === "SETTINGS" ? 'bg-blue-600 text-white shadow-lg shadow-blue-900/40' : 'text-gray-400 hover:text-gray-200'}`}
              >
                SETTINGS
              </button>
            </div>
          )}
          {view === "SESSION" && (
            <button
              onClick={handleBack}
              className="text-sm text-gray-400 hover:text-white px-3 py-1 bg-gray-800 rounded transition-colors"
            >
              ← Change Game
            </button>
          )}
        </div>
      </header>

      {/* Content */}
      <div className="flex-1 p-4">
        {view === "GAME_SELECTION" && (
          <div className="max-w-4xl mx-auto mt-10">
            <h2 className="text-2xl font-bold mb-6 text-center text-gray-200">Select a Game</h2>
            <GameGrid onSelectGame={handleSelectGame} />
          </div>
        )}

        {view === "SESSION" && selectedGame && (
          <div key={activeTab} className="animate-fade-in">
            {activeTab === "DECK" && <Deck game={selectedGame} />}
            {activeTab === "HISTORY" && <History />}
            {activeTab === "SETTINGS" && <Settings />}
          </div>
        )}
      </div>
    </main>
  );
}

export default App;
