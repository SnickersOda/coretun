import { useEffect, useState } from 'react';
import { Activity, ArrowDown, ArrowUp, Clock } from 'lucide-react';
import { useConnectionStore } from '@/store/useConnectionStore';
import { getConnectionStatus, getTrafficStats } from '@/lib/api';
import { formatSpeed, formatDuration } from '@/lib/utils';
import { cn } from '@/lib/utils';

export function StatusBar() {
  const { status, traffic, setStatus, setTraffic } = useConnectionStore();
  const [uptime, setUptime] = useState(0);

  useEffect(() => {
    const fetchStatus = async () => {
      try {
        const s = await getConnectionStatus();
        setStatus(s);
        setUptime(s.uptime);
      } catch (error) {
        console.error('Failed to fetch status:', error);
      }
    };

    const fetchTraffic = async () => {
      try {
        const t = await getTrafficStats();
        setTraffic(t);
      } catch (error) {
        console.error('Failed to fetch traffic:', error);
      }
    };

    fetchStatus();
    fetchTraffic();

    const statusInterval = setInterval(fetchStatus, 1000);
    const trafficInterval = setInterval(fetchTraffic, 1000);

    return () => {
      clearInterval(statusInterval);
      clearInterval(trafficInterval);
    };
  }, [setStatus, setTraffic]);

  return (
    <div className="h-12 border-t border-border bg-card flex items-center px-4 gap-6">
      <div className="flex items-center gap-2">
        <Activity
          className={cn(
            'w-4 h-4',
            status?.connected ? 'text-green-500 animate-pulse' : 'text-gray-500'
          )}
        />
        <span className="text-sm font-medium">
          {status?.connected ? 'Connected' : 'Disconnected'}
        </span>
        {status?.node_name && (
          <span className="text-sm text-muted-foreground">• {status.node_name}</span>
        )}
      </div>

      {status?.connected && (
        <>
          <div className="flex items-center gap-2">
            <Clock className="w-4 h-4 text-muted-foreground" />
            <span className="text-sm">{formatDuration(uptime)}</span>
          </div>

          {traffic && (
            <>
              <div className="flex items-center gap-2">
                <ArrowUp className="w-4 h-4 text-blue-500" />
                <span className="text-sm">{formatSpeed(traffic.upload_speed)}</span>
              </div>

              <div className="flex items-center gap-2">
                <ArrowDown className="w-4 h-4 text-green-500" />
                <span className="text-sm">{formatSpeed(traffic.download_speed)}</span>
              </div>
            </>
          )}
        </>
      )}

      <div className="ml-auto flex items-center gap-2">
        <div
          className={cn(
            'px-2 py-1 rounded text-xs font-medium',
            status?.mode === 'system' && 'bg-blue-500/20 text-blue-400',
            status?.mode === 'tun' && 'bg-purple-500/20 text-purple-400',
            status?.mode === 'manual' && 'bg-gray-500/20 text-gray-400'
          )}
        >
          {status?.mode?.toUpperCase() || 'N/A'}
        </div>
      </div>
    </div>
  );
}
