import { useEffect, useState } from 'react';
import { Plus, Trash2, RefreshCw } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useSubscriptionStore } from '@/store/useSubscriptionStore';
import { useNodesStore } from '@/store/useNodesStore';
import { addSubscription, updateSubscription, removeSubscription, getSubscriptions, getNodes } from '@/lib/api';
import { useToast } from '@/components/ui/use-toast';

export function Subscriptions() {
  const { subscriptions, setSubscriptions } = useSubscriptionStore();
  const { setNodes } = useNodesStore();
  const { toast } = useToast();
  const [showAddDialog, setShowAddDialog] = useState(false);
  const [subUrl, setSubUrl] = useState('');
  const [subName, setSubName] = useState('');
  const [updating, setUpdating] = useState<string | null>(null);

  useEffect(() => {
    loadSubscriptions();
  }, []);

  const loadSubscriptions = async () => {
    try {
      const subs = await getSubscriptions();
      setSubscriptions(subs);
    } catch (error) {
      console.error('Failed to load subscriptions:', error);
    }
  };

  const loadNodes = async () => {
    try {
      const nodesList = await getNodes();
      setNodes(nodesList);
    } catch (error) {
      console.error('Failed to load nodes:', error);
    }
  };

  const handleAddSubscription = async () => {
    if (!subUrl.trim()) {
      toast({
        title: 'Error',
        description: 'Please enter a subscription URL',
        variant: 'destructive',
      });
      return;
    }

    try {
      const sub = await addSubscription(subName || 'My Subscription', subUrl, 24);
      await loadSubscriptions();
      await loadNodes();
      setSubUrl('');
      setSubName('');
      setShowAddDialog(false);
      toast({
        title: 'Success',
        description: `Subscription added with ${sub.node_count} servers`,
      });
    } catch (error: any) {
      toast({
        title: 'Failed to Add Subscription',
        description: error.toString(),
        variant: 'destructive',
      });
    }
  };

  const handleUpdateSubscription = async (id: string) => {
    setUpdating(id);
    try {
      await updateSubscription(id);
      await loadSubscriptions();
      await loadNodes();
      toast({
        title: 'Success',
        description: 'Subscription updated successfully',
      });
    } catch (error: any) {
      toast({
        title: 'Update Failed',
        description: error.toString(),
        variant: 'destructive',
      });
    } finally {
      setUpdating(null);
    }
  };

  const handleRemoveSubscription = async (id: string) => {
    try {
      await removeSubscription(id);
      await loadSubscriptions();
      await loadNodes();
      toast({
        title: 'Success',
        description: 'Subscription removed successfully',
      });
    } catch (error: any) {
      toast({
        title: 'Failed to Remove Subscription',
        description: error.toString(),
        variant: 'destructive',
      });
    }
  };

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="p-4 border-b border-border">
        <div className="flex items-center justify-between mb-3">
          <h2 className="text-2xl font-bold">Subscriptions</h2>
          <Button onClick={() => setShowAddDialog(!showAddDialog)} size="sm">
            <Plus className="w-4 h-4 mr-2" />
            Add
          </Button>
        </div>
        <p className="text-sm text-muted-foreground">Manage your subscription links</p>
      </div>

      {/* Add Dialog */}
      {showAddDialog && (
        <div className="p-4 border-b border-border bg-card/50">
          <h3 className="font-semibold mb-3">Add Subscription</h3>
          <div className="space-y-3">
            <Input
              placeholder="Subscription name (optional)"
              value={subName}
              onChange={(e) => setSubName(e.target.value)}
            />
            <Input
              placeholder="Subscription URL"
              value={subUrl}
              onChange={(e) => setSubUrl(e.target.value)}
            />
            <div className="flex gap-2">
              <Button onClick={handleAddSubscription} className="flex-1">Add</Button>
              <Button variant="outline" onClick={() => setShowAddDialog(false)}>Cancel</Button>
            </div>
          </div>
        </div>
      )}

      {/* Subscription List */}
      <div className="flex-1 overflow-y-auto">
        {subscriptions.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full p-8 text-center">
            <p className="text-muted-foreground mb-2">No subscriptions</p>
            <p className="text-sm text-muted-foreground">Add a subscription URL to get started</p>
          </div>
        ) : (
          <div className="divide-y divide-border">
            {subscriptions.map((sub) => (
              <div key={sub.id} className="p-4">
                <div className="flex items-start justify-between mb-2">
                  <div className="flex-1 min-w-0">
                    <h3 className="font-semibold truncate">{sub.name}</h3>
                    <p className="text-xs text-muted-foreground truncate mt-1">{sub.url}</p>
                  </div>
                </div>

                <div className="flex items-center justify-between mt-3">
                  <div className="text-xs text-muted-foreground">
                    <div className="flex items-center gap-3">
                      <span>{sub.node_count} servers</span>
                      {sub.last_updated && (
                        <span>Updated: {new Date(sub.last_updated).toLocaleDateString()}</span>
                      )}
                    </div>
                  </div>
                  <div className="flex gap-2">
                    <Button
                      size="sm"
                      variant="outline"
                      onClick={() => handleUpdateSubscription(sub.id)}
                      disabled={updating === sub.id}
                    >
                      <RefreshCw className={`w-3 h-3 mr-1 ${updating === sub.id ? 'animate-spin' : ''}`} />
                      Update
                    </Button>
                    <Button
                      size="sm"
                      variant="destructive"
                      onClick={() => handleRemoveSubscription(sub.id)}
                    >
                      <Trash2 className="w-3 h-3" />
                    </Button>
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
