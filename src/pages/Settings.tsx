import { useEffect, useState } from 'react';
import { Save } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { useSettingsStore } from '@/store/useSettingsStore';
import { useLanguageStore } from '@/store/useLanguageStore';
import { getSettings, saveSettings } from '@/lib/api';
import { useToast } from '@/components/ui/use-toast';
import { useTranslation } from '@/hooks/useTranslation';

export function Settings() {
  const { settings, setSettings } = useSettingsStore();
  const { language, setLanguage } = useLanguageStore();
  const { t } = useTranslation();
  const { toast } = useToast();
  const [localSettings, setLocalSettings] = useState(settings);

  useEffect(() => {
    loadSettings();
  }, []);

  const loadSettings = async () => {
    try {
      const s = await getSettings();
      setSettings(s);
      setLocalSettings(s);
    } catch (error) {
      console.error('Failed to load settings:', error);
    }
  };

  const handleSave = async () => {
    if (!localSettings) return;
    
    try {
      await saveSettings(localSettings);
      setSettings(localSettings);
      toast({
        title: t('settingsSaved'),
        description: t('settingsSavedDescription'),
      });
    } catch (error: any) {
      toast({
        title: t('failedToSaveSettings'),
        description: error.toString(),
        variant: 'destructive',
      });
    }
  };

  if (!localSettings || !localSettings.general) {
    return (
      <div className="flex items-center justify-center h-full">
        <p className="text-muted-foreground">{t('loadingSettings')}</p>
      </div>
    );
  }

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="p-4 border-b border-border">
        <h2 className="text-2xl font-bold mb-1">{t('settingsTitle')}</h2>
        <p className="text-sm text-muted-foreground">{t('settingsDescription')}</p>
      </div>

      {/* Settings Content */}
      <div className="flex-1 overflow-y-auto p-4 space-y-6">
        {/* General */}
        <div className="space-y-4">
          <h3 className="text-lg font-semibold">{t('general')}</h3>
          
          {/* Language Selector */}
          <div className="space-y-2">
            <Label htmlFor="language">{t('language')}</Label>
            <select
              id="language"
              value={language}
              onChange={(e) => setLanguage(e.target.value as 'ru' | 'en')}
              className="w-full px-3 py-2 bg-white/5 border border-white/10 rounded-lg text-gray-200 focus:border-cyan-500/50 focus:ring-cyan-500/20 focus:outline-none"
            >
              <option value="ru">Русский</option>
              <option value="en">English</option>
            </select>
          </div>
          
          <div className="flex items-center justify-between">
            <div className="space-y-0.5">
              <Label>{t('launchAtStartup')}</Label>
              <p className="text-sm text-muted-foreground">{t('launchAtStartupDescription')}</p>
            </div>
            <Switch
              checked={localSettings.general.launch_at_startup}
              onCheckedChange={(checked) =>
                setLocalSettings({
                  ...localSettings,
                  general: { ...localSettings.general, launch_at_startup: checked }
                })
              }
            />
          </div>

          <div className="flex items-center justify-between">
            <div className="space-y-0.5">
              <Label>{t('minimizeToTray')}</Label>
              <p className="text-sm text-muted-foreground">{t('minimizeToTrayDescription')}</p>
            </div>
            <Switch
              checked={localSettings.general.minimize_to_tray}
              onCheckedChange={(checked) =>
                setLocalSettings({
                  ...localSettings,
                  general: { ...localSettings.general, minimize_to_tray: checked }
                })
              }
            />
          </div>
        </div>

        {/* Proxy */}
        <div className="space-y-4">
          <h3 className="text-lg font-semibold">{t('proxy')}</h3>
          
          <div className="space-y-2">
            <Label htmlFor="socks-port">{t('socks5Port')}</Label>
            <Input
              id="socks-port"
              type="number"
              value={localSettings.proxy.socks5_port}
              onChange={(e) =>
                setLocalSettings({
                  ...localSettings,
                  proxy: { ...localSettings.proxy, socks5_port: parseInt(e.target.value) || 10808 }
                })
              }
            />
          </div>

          <div className="space-y-2">
            <Label htmlFor="http-port">{t('httpPort')}</Label>
            <Input
              id="http-port"
              type="number"
              value={localSettings.proxy.http_port}
              onChange={(e) =>
                setLocalSettings({
                  ...localSettings,
                  proxy: { ...localSettings.proxy, http_port: parseInt(e.target.value) || 10809 }
                })
              }
            />
          </div>

          <div className="flex items-center justify-between">
            <div className="space-y-0.5">
              <Label>{t('allowLan')}</Label>
              <p className="text-sm text-muted-foreground">{t('allowLan')}</p>
            </div>
            <Switch
              checked={localSettings.proxy.allow_lan}
              onCheckedChange={(checked) =>
                setLocalSettings({
                  ...localSettings,
                  proxy: { ...localSettings.proxy, allow_lan: checked }
                })
              }
            />
          </div>

          <div className="flex items-center justify-between">
            <div className="space-y-0.5">
              <Label>{t('useSystemProxy')}</Label>
              <p className="text-sm text-muted-foreground">{t('useSystemProxyDescription')}</p>
            </div>
            <Switch
              checked={localSettings.proxy.use_system_proxy}
              onCheckedChange={(checked) =>
                setLocalSettings({
                  ...localSettings,
                  proxy: { ...localSettings.proxy, use_system_proxy: checked }
                })
              }
            />
          </div>
        </div>

        {/* Connection */}
        <div className="space-y-4">
          <h3 className="text-lg font-semibold">{t('connection')}</h3>
          
          <div className="flex items-center justify-between">
            <div className="space-y-0.5">
              <Label>{t('autoConnect')}</Label>
              <p className="text-sm text-muted-foreground">{t('autoConnectDescription')}</p>
            </div>
            <Switch
              checked={localSettings.connection.auto_connect}
              onCheckedChange={(checked) =>
                setLocalSettings({
                  ...localSettings,
                  connection: { ...localSettings.connection, auto_connect: checked }
                })
              }
            />
          </div>

          <div className="flex items-center justify-between">
            <div className="space-y-0.5">
              <Label>{t('reconnectOnNetworkChange')}</Label>
              <p className="text-sm text-muted-foreground">{t('reconnectOnNetworkChangeDescription')}</p>
            </div>
            <Switch
              checked={localSettings.connection.reconnect_on_network_change}
              onCheckedChange={(checked) =>
                setLocalSettings({
                  ...localSettings,
                  connection: { ...localSettings.connection, reconnect_on_network_change: checked }
                })
              }
            />
          </div>
        </div>
      </div>

      {/* Save Button */}
      <div className="p-4 border-t border-border">
        <Button onClick={handleSave} className="w-full">
          <Save className="w-4 h-4 mr-2" />
          {t('saveSettings')}
        </Button>
      </div>
    </div>
  );
}
