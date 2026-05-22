import { useState } from 'react';
import { Toaster } from './components/ui/toaster';
import { Dashboard } from './pages/Dashboard';
import { Subscriptions } from './pages/Subscriptions';
import { Settings } from './pages/Settings';
import { Settings as SettingsIcon, List, Home } from 'lucide-react';
import { cn } from './lib/utils';
import { useTranslation } from './hooks/useTranslation';

function App() {
  const [currentPage, setCurrentPage] = useState('home');
  const { t } = useTranslation();

  const renderPage = () => {
    switch (currentPage) {
      case 'home':
        return <Dashboard />;
      case 'subscriptions':
        return <Subscriptions />;
      case 'settings':
        return <Settings />;
      default:
        return <Dashboard />;
    }
  };

  return (
    <div className="flex flex-col h-screen bg-gradient-to-br from-slate-950 via-slate-900 to-slate-950 text-foreground">
      <div className="flex-1 overflow-y-auto">{renderPage()}</div>
      
      {/* Bottom Navigation */}
      <div className="border-t border-white/10 bg-black/40 backdrop-blur-xl">
        <div className="flex items-center justify-around h-16 px-4">
          <button
            onClick={() => setCurrentPage('home')}
            className={cn(
              'flex flex-col items-center gap-1 px-6 py-2 rounded-xl transition-all',
              currentPage === 'home'
                ? 'text-cyan-400 bg-cyan-500/10'
                : 'text-gray-400 hover:text-gray-300 hover:bg-white/5'
            )}
          >
            <Home className="w-5 h-5" />
            <span className="text-xs font-medium">{t('home')}</span>
          </button>
          
          <button
            onClick={() => setCurrentPage('subscriptions')}
            className={cn(
              'flex flex-col items-center gap-1 px-6 py-2 rounded-xl transition-all',
              currentPage === 'subscriptions'
                ? 'text-cyan-400 bg-cyan-500/10'
                : 'text-gray-400 hover:text-gray-300 hover:bg-white/5'
            )}
          >
            <List className="w-5 h-5" />
            <span className="text-xs font-medium">{t('subscriptions')}</span>
          </button>
          
          <button
            onClick={() => setCurrentPage('settings')}
            className={cn(
              'flex flex-col items-center gap-1 px-6 py-2 rounded-xl transition-all',
              currentPage === 'settings'
                ? 'text-cyan-400 bg-cyan-500/10'
                : 'text-gray-400 hover:text-gray-300 hover:bg-white/5'
            )}
          >
            <SettingsIcon className="w-5 h-5" />
            <span className="text-xs font-medium">{t('settings')}</span>
          </button>
        </div>
      </div>
      
      <Toaster />
    </div>
  );
}

export default App;
