import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Game } from "../../types/game";
import { GameCard } from "./GameCard";

interface GameGridProps {
    onSelectGame: (game: Game) => void;
}

export function GameGrid({ onSelectGame }: GameGridProps) {
    const [games, setGames] = useState<Game[]>([]);
    const [loading, setLoading] = useState(true);

    useEffect(() => {
        async function loadGames() {
            try {
                // Ensure data exists (Dev only)
                await invoke("seed_games");
                const data = await invoke<Game[]>("get_games");
                setGames(data);
            } catch (err) {
                console.error("Failed to load games:", err);
            } finally {
                setLoading(false);
            }
        }
        loadGames();
    }, []);

    if (loading) {
        return <div className="text-gray-400 animate-pulse text-center mt-20">Loading games...</div>;
    }

    return (
        <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-4 p-4">
            {games.map((game) => (
                <GameCard key={game.id} game={game} onClick={onSelectGame} />
            ))}
        </div>
    );
}
