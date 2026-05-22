import { useEffect, useState } from 'react';
import { Search, Zap, Plus, Trash2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useNodesStore } from '@/store/useNodesStore';
import { getNodes, testNodeLatency, testAllNodes, addManualNode, removeNode } from '@/lib/api';
import { useToast } from '@/components/ui/use-toast';
import { getLatencyColor, getCountryFlag } from '@/lib/utils';
import { cn } from '@/lib/utils';

export function Nodes() {
  const { filteredNodes, searchQuery, setNodes, setSearchQuery, updateNodeLatency } = useNodesStore();
  const { toast } = useToast();
  const [testing, setTesting] = useState(false);
  const [showAddDialog, setShowAddDialog] = useState(false);
  const [nodeUri, setNodeUri] = useState('');

  useEffect(() => {
    loadNodes();
  }, []);

  const loadNodes = async () => {
    try {
      const nodes = await getNodes();
      setNodes(nodes);
    } catch (error) {
      console.error('Failed to load nodes:', error);
    }
  };

  const handleTestAll = async () => {
    setTesting(true);
    try {
      const results = await testAllNodes(3000);
      results.forEach(([nodeId, result]) => {
        if ('Ok' in result && result.Ok !== undefined) {
          updateNodeLatency(nodeId, result.Ok);
        }
      });
      toast({
        title: 'Test Complete',
        description: `Tested ${results.length} nodes`,
      });
    } catch (error: any) {
      toast({
        title: 'Test Failed',
        description: error.toString(),
        variant: 'destructive',
      });
    } finally {
      setTesting(false);
    }
  };

  const handleTestNode = async (nodeId: string) => {
    try {
      const latency = await testNodeLatency(nodeId, 3000);
      updateNodeLatency(nodeId, latency);
      toast({
        title: 'Test Complete',
        description: `Latency: ${latency}ms`,
      });
    } catch (error: any) {
      toast({
        title: 'Test Failed',
        description: error.toString(),
        variant: 'destructive',
      });
    }
  };

  const handleAddNode = async () => {
    if (!nodeUri.trim()) return;

    try {
      await addManualNode(nodeUri);
      await loadNodes();
      setNodeUri('');
      setShowAddDialog(false);
      toast({
        title: 'Node Added',
        description: 'Manual node added successfully',
      });
    } catch (error: any) {
      toast({
        title: 'Failed to Add Node',
        description: error.toString(),
        variant: 'destructive',
      });
    }
  };

  const handleRemoveNode = async (nodeId: string) => {
    try {
      await removeNode(nodeId);
      await loadNodes();
      toast({
        title: 'Node Removed',
        description: 'Node removed successfully',
      });
    } catch (error: any) {
      toast({
        title: 'Failed to Remove Node',
        description: error.toString(),
        variant: 'destructive',
      });
    }
  };

  const getProtocolBadge = (protocol: any) => {
    const type = protocol.type || 'unknown';
    const colors: Record<string, string> = {
      vless: 'bg-blue-500/20 text-blue-400',
      vmess: 'bg-purple-500/20 text-purple-400',
      trojan: 'bg-red-500/20 text-red-400',
      shadowsocks: 'bg-green-500/20 text-green-400',
      hysteria2: 'bg-yellow-500/20 text-yellow-400',
    };
    return colors[type] || 'bg-gray-500/20 text-gray-400';
  };

  return (
    <div className="p-6 space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-3xl font-bold">Nodes</h2>
          <p className="text-muted-foreground">Manage and test your proxy nodes</p>
        </div>
        <div className="flex gap-2">
          <Button onClick={() => setShowAddDialog(!showAddDialog)} variant="outline">
            <Plus className="w-4 h-4 mr-2" />
            Add Node
          </Button>
          <Button onClick={handleTestAll} disabled={testing}>
            <Zap className="w-4 h-4 mr-2" />
            {testing ? 'Testing...' : 'Test All'}
          </Button>
        </div>
      </div>

      {showAddDialog && (
        <div className="p-4 border border-border rounded-lg bg-card">
          <h3 className="text-lg font-semibold mb-3">Add Manual Node</h3>
          <div className="flex gap-2">
            <Input
              placeholder="Paste node URI (vless://, vmess://, trojan://, etc.)"
              value={nodeUri}
              onChange={(e) => setNodeUri(e.target.value)}
            />
            <Button onClick={handleAddNode}>Add</Button>
            <Button variant="outline" onClick={() => setShowAddDialog(false)}>
              Cancel
            </Button>
          </div>
        </div>
      )}

      <div className="flex gap-4">
        <div className="relative flex-1">
          <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 w-4 h-4 text-muted-foreground" />
          <Input
            placeholder="Search nodes..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            className="pl-10"
          />
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
        {filteredNodes.map((node) => (
          <div key={node.id} className="p-4 border border-border rounded-lg bg-card hover:border-primary/50 transition-colors">
            <div className="flex items-start justify-between mb-3">
              <div className="flex items-center gap-2">
                <span className="text-2xl">{getCountryFlag(node.country_code)}</span>
                <div>
                  <h3 className="font-semibold text-sm">{node.name}</h3>
                  <span className={cn('text-xs px-2 py-0.5 rounded', getProtocolBadge(node.protocol))}>
                    {node.protocol.type?.toUpperCase() || 'UNKNOWN'}
                  </span>
                </div>
              </div>
              <button
                onClick={() => handleRemoveNode(node.id)}
                className="text-muted-foreground hover:text-destructive transition-colors"
              >
                <Trash2 className="w-4 h-4" />
              </button>
            </div>

            <div className="flex items-center justify-between">
              <div>
                {node.latency ? (
                  <span className={cn('text-sm font-medium', getLatencyColor(node.latency))}>
                    {node.latency}ms
                  </span>
                ) : (
                  <span className="text-sm text-muted-foreground">Not tested</span>
                )}
              </div>
              <Button size="sm" variant="outline" onClick={() => handleTestNode(node.id)}>
                <Zap className="w-3 h-3 mr-1" />
                Test
              </Button>
            </div>
          </div>
        ))}
      </div>

      {filteredNodes.length === 0 && (
        <div className="text-center py-12">
          <p className="text-muted-foreground">No nodes found. Add a subscription or manual node to get started.</p>
        </div>
      )}
    </div>
  );
}
