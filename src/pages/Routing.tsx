import { useEffect, useState } from 'react';
import { Save } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { getRoutingRules, saveRoutingRules, getRoutingPresets, RoutingRule } from '@/lib/api';
import { useToast } from '@/components/ui/use-toast';

export function Routing() {
  const [rules, setRules] = useState<RoutingRule[]>([]);
  const [presets, setPresets] = useState<Array<[string, RoutingRule[]]>>([]);
  const { toast } = useToast();

  useEffect(() => {
    loadRules();
    loadPresets();
  }, []);

  const loadRules = async () => {
    try {
      const r = await getRoutingRules();
      setRules(r);
    } catch (error) {
      console.error('Failed to load routing rules:', error);
    }
  };

  const loadPresets = async () => {
    try {
      const p = await getRoutingPresets();
      setPresets(p);
    } catch (error) {
      console.error('Failed to load presets:', error);
    }
  };

  const handleSave = async () => {
    try {
      await saveRoutingRules(rules);
      toast({
        title: 'Rules Saved',
        description: 'Routing rules saved successfully',
      });
    } catch (error: any) {
      toast({
        title: 'Failed to Save Rules',
        description: error.toString(),
        variant: 'destructive',
      });
    }
  };

  const handleToggleRule = (id: string) => {
    setRules(rules.map((r) => (r.id === id ? { ...r, enabled: !r.enabled } : r)));
  };

  const handleApplyPreset = (presetRules: RoutingRule[]) => {
    setRules(presetRules);
    toast({
      title: 'Preset Applied',
      description: 'Routing preset applied. Click Save to persist changes.',
    });
  };

  const getActionBadge = (action: string) => {
    const colors: Record<string, string> = {
      proxy: 'bg-blue-500/20 text-blue-400',
      direct: 'bg-green-500/20 text-green-400',
      block: 'bg-red-500/20 text-red-400',
    };
    return colors[action] || 'bg-gray-500/20 text-gray-400';
  };

  return (
    <div className="p-6 space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-3xl font-bold">Routing</h2>
          <p className="text-muted-foreground">Configure traffic routing rules</p>
        </div>
        <Button onClick={handleSave}>
          <Save className="w-4 h-4 mr-2" />
          Save Rules
        </Button>
      </div>

      <div className="space-y-4">
        <div>
          <h3 className="text-lg font-semibold mb-3">Presets</h3>
          <div className="flex gap-2">
            {presets.map(([name, presetRules]) => (
              <Button key={name} variant="outline" onClick={() => handleApplyPreset(presetRules)}>
                {name}
              </Button>
            ))}
          </div>
        </div>

        <div>
          <h3 className="text-lg font-semibold mb-3">Active Rules</h3>
          <div className="space-y-2">
            {rules.map((rule) => (
              <div key={rule.id} className="p-4 border border-border rounded-lg bg-card flex items-center justify-between">
                <div className="flex items-center gap-4">
                  <Switch checked={rule.enabled} onCheckedChange={() => handleToggleRule(rule.id)} />
                  <div>
                    <h4 className="font-medium">{rule.name}</h4>
                    <p className="text-sm text-muted-foreground">Priority: {rule.priority}</p>
                  </div>
                </div>
                <div className={`px-3 py-1 rounded text-sm font-medium ${getActionBadge(rule.action)}`}>
                  {rule.action.toUpperCase()}
                </div>
              </div>
            ))}
          </div>
        </div>

        {rules.length === 0 && (
          <div className="text-center py-12">
            <p className="text-muted-foreground">No routing rules configured. Apply a preset to get started.</p>
          </div>
        )}
      </div>
    </div>
  );
}
