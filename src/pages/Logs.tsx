import { useEffect, useState } from 'react';
import { RefreshCw, Trash2, Copy } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { getLogs, clearLogs } from '@/lib/api';
import { useToast } from '@/components/ui/use-toast';

export function Logs() {
  const [logs, setLogs] = useState<string[]>([]);
  const { toast } = useToast();

  useEffect(() => {
    loadLogs();
    const interval = setInterval(loadLogs, 2000);
    return () => clearInterval(interval);
  }, []);

  const loadLogs = async () => {
    try {
      const l = await getLogs();
      setLogs(l);
    } catch (error) {
      console.error('Failed to load logs:', error);
    }
  };

  const handleClear = async () => {
    try {
      await clearLogs();
      setLogs([]);
      toast({
        title: 'Logs Cleared',
        description: 'All logs have been cleared',
      });
    } catch (error: any) {
      toast({
        title: 'Failed to Clear Logs',
        description: error.toString(),
        variant: 'destructive',
      });
    }
  };

  const handleCopy = () => {
    navigator.clipboard.writeText(logs.join('\n'));
    toast({
      title: 'Copied',
      description: 'Logs copied to clipboard',
    });
  };

  return (
    <div className="p-6 space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-3xl font-bold">Logs</h2>
          <p className="text-muted-foreground">View application logs</p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" onClick={loadLogs}>
            <RefreshCw className="w-4 h-4 mr-2" />
            Refresh
          </Button>
          <Button variant="outline" onClick={handleCopy}>
            <Copy className="w-4 h-4 mr-2" />
            Copy
          </Button>
          <Button variant="destructive" onClick={handleClear}>
            <Trash2 className="w-4 h-4 mr-2" />
            Clear
          </Button>
        </div>
      </div>

      <div className="border border-border rounded-lg bg-card p-4 h-[600px] overflow-y-auto font-mono text-sm">
        {logs.length === 0 ? (
          <p className="text-muted-foreground">No logs available</p>
        ) : (
          logs.map((log, index) => (
            <div key={index} className="py-1 hover:bg-accent/50">
              {log}
            </div>
          ))
        )}
      </div>
    </div>
  );
}
