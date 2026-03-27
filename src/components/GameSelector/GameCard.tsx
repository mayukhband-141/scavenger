import { Game } from "../../types/game";

interface GameCardProps {
    game: Game;
    onClick: (game: Game) => void;
}

export function GameCard({ game, onClick }: GameCardProps) {
    return (
        <div
            onClick={() => onClick(game)}
            className="bg-gray-800 hover:bg-gray-700 border border-gray-700 rounded-xl p-6 cursor-pointer transition-all hover:scale-105 flex flex-col items-center gap-4 text-center group"
        >
            <div className="w-16 h-16 rounded-full bg-blue-900/50 flex items-center justify-center text-2xl font-bold text-blue-400 group-hover:text-white transition-colors">
                {game.name.charAt(0)}
            </div>
            <h3 className="text-lg font-semibold text-gray-100 group-hover:text-white">
                {game.name}
            </h3>
        </div>
    );
}
