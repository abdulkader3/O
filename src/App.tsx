import { useState } from "react";
import { HomePage } from "./pages/HomePage";
import { useFlashlight } from "./hooks/useFlashlight";

type Page = "home" | "settings";

function App() {
  const [currentPage, setCurrentPage] = useState<Page>("home");
  const { isOn, brightnessInfo, toggle } = useFlashlight();

  return (
    <div className={`h-full w-full ${isOn ? "bg-white" : "bg-surface"}`}>
      <div className="h-full w-full">
        {currentPage === "home" && !isOn && (
          <HomePage
            onNavigate={(page: Page) => setCurrentPage(page)}
            isOn={isOn}
            brightnessInfo={brightnessInfo}
            onToggle={toggle}
          />
        )}
        {currentPage === "home" && isOn && (
          <div
            className="h-full w-full flex items-center justify-center"
            onMouseMove={() => {}}
          >
            <button
              onClick={toggle}
              className="w-40 h-40 rounded-full bg-black/10 backdrop-blur-sm border border-black/20
                flex items-center justify-center cursor-default
                hover:bg-black/20 transition-all duration-200"
            >
              <svg className="w-16 h-16 text-black" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <path d="M9 18h6" />
                <path d="M10 22h4" />
                <path d="M15.09 14c.18-.98.65-1.74 1.41-2.5A4.65 4.65 0 0 0 18 8 6 6 0 0 0 6 8c0 1 .23 2.23 1.5 3.5A4.61 4.61 0 0 1 8.91 14" />
              </svg>
            </button>
          </div>
        )}
      </div>
    </div>
  );
}

export default App;
