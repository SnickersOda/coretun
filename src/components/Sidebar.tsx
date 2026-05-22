import { Activity, Globe, List, Route, Settings, FileText } from 'lucide-react';
import { cn } from '@/lib/utils';

interface SidebarProps {
  currentPage: string;
  onPageChange: (page: string) => void;
}

const menuItems = [
  { id: 'dashboard', label: 'Dashboard', icon: Activity },
  { id: 'nodes', label: 'Nodes', icon: Globe },
  { id: 'subscriptions', label: 'Subscriptions', icon: List },
  { id: 'routing', label: 'Routing', icon: Route },
  { id: 'logs', label: 'Logs', icon: FileText },
  { id: 'settings', label: 'Settings', icon: Settings },
];

export function Sidebar({ currentPage, onPageChange }: SidebarProps) {
  return (
    <div className="w-64 h-screen glassmorphism flex flex-col">
      <div className="p-6">
        <h1 className="text-2xl font-bold text-primary">ProxyVPN</h1>
        <p className="text-sm text-muted-foreground">Desktop Client</p>
      </div>

      <nav className="flex-1 px-3">
        {menuItems.map((item) => {
          const Icon = item.icon;
          return (
            <button
              key={item.id}
              onClick={() => onPageChange(item.id)}
              className={cn(
                'w-full flex items-center gap-3 px-4 py-3 rounded-lg mb-1 transition-colors',
                currentPage === item.id
                  ? 'bg-primary text-primary-foreground'
                  : 'text-muted-foreground hover:bg-accent hover:text-accent-foreground'
              )}
            >
              <Icon className="w-5 h-5" />
              <span>{item.label}</span>
            </button>
          );
        })}
      </nav>

      <div className="p-4 border-t border-border">
        <div className="text-xs text-muted-foreground">
          <div>Version 1.0.0</div>
          <div>© 2024 ProxyVPN</div>
        </div>
      </div>
    </div>
  );
}
