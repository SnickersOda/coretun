import { useEffect, useState } from 'react';
import { Power, Download, Zap, Search, AlertCircle, Clock } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useConnectionStore } from '@/store/useConnectionStore';
import { useNodesStore } from '@/store/useNodesStore';
import { connectNode, disconnect, downloadXrayCore, getXrayVersion, getNodes, testNodeLatency, testAllNodes, getConnectionStatus, getMyIp } from '@/lib/api';
import { useToast } from '@/components/ui/use-toast';
import { cn, getLatencyColor, extractCountryFromName } from '@/lib/utils';
import { useTranslation } from '@/hooks/useTranslation';

export function Dashboard() {
  const { status, setStatus } = useConnectionStore();
  const { nodes, setNodes, updateNodeLatency } = useNodesStore();
  const { t } = useTranslation();
  const { toast } = useToast();
  const [selectedNode, setSelectedNode] = useState<string | null>(null);
  const [xrayVersion, setXrayVersion] = useState<string>('');
  const [downloading, setDownloading] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [connecting, setConnecting] = useState(false);
  const [loading, setLoading] = useState(true);
  const [testingAll, setTestingAll] = useState(false);
  const [ipInfo, setIpInfo] = useState<{ ip: string; country: string; city: string } | null>(null);

  useEffect(() => {
    loadXrayVersion();
    loadNodes();
    loadConnectionStatus();
    loadIpInfo();
  }, []);

  // Poll connection status every 2 seconds
  useEffect(() => {
    const interval = setInterval(() => {
      loadConnectionStatus();
    }, 2000);
    return () => clearInterval(interval);
  }, []);

  // Poll IP info every 10 seconds
  useEffect(() => {
    loadIpInfo(); // Load immediately
    const interval = setInterval(() => {
      loadIpInfo();
    }, 10000); // Every 10 seconds
    return () => clearInterval(interval);
  }, []);

  // Remove connection timer - we'll calculate from connected_at

  const loadConnectionStatus = async () => {
    try {
      const connectionStatus = await getConnectionStatus();
      setStatus(connectionStatus);
      if (connectionStatus.connected && connectionStatus.node_id) {
        setSelectedNode(connectionStatus.node_id);
      }
    } catch (error) {
      console.error('Failed to load connection status:', error);
    }
  };

  const loadIpInfo = async () => {
    try {
      const data = await getMyIp();
      setIpInfo({
        ip: data.ip,
        country: data.country_name || 'Unknown',
        city: data.city || 'Unknown',
      });
    } catch (error) {
      console.error('Failed to load IP info:', error);
      setIpInfo(null);
    }
  };

  const loadXrayVersion = async () => {
    try {
      const version = await getXrayVersion();
      setXrayVersion(version);
    } catch (error) {
      console.error('Failed to get xray version:', error);
      setXrayVersion('Not installed');
    }
  };

  const loadNodes = async () => {
    setLoading(true);
    try {
      const nodesList = await getNodes();
      console.log('Loaded nodes:', nodesList.length);
      if (nodesList.length > 0) {
        console.log('First node full object:', JSON.stringify(nodesList[0], null, 2));
        console.log('First node protocol:', nodesList[0].protocol);
        console.log('First node protocol type:', nodesList[0].protocol?.type);
      }
      console.log('Nodes with protocol:', nodesList.filter(n => n.protocol).length);
      console.log('Nodes without protocol:', nodesList.filter(n => !n.protocol).length);
      setNodes(nodesList);
    } catch (error) {
      console.error('Failed to load nodes:', error);
    } finally {
      setLoading(false);
    }
  };

  const handleConnect = async (nodeId: string) => {
    if (xrayVersion === 'Not installed') {
      toast({
        title: 'Xray не установлен',
        description: 'Сначала загрузите Xray core',
        variant: 'destructive',
      });
      return;
    }

    setConnecting(true);
    try {
      // If already connected, disconnect first then connect to new server
      if (status?.connected) {
        await disconnect();
        // Small delay to ensure clean disconnect
        await new Promise(resolve => setTimeout(resolve, 500));
      }
      
      await connectNode(nodeId, 'system');
      setSelectedNode(nodeId);
      await loadConnectionStatus();
      toast({
        title: t('connected'),
        description: t('connectedSuccess'),
      });
    } catch (error: any) {
      toast({
        title: t('connectionFailed'),
        description: error.toString(),
        variant: 'destructive',
      });
    } finally {
      setConnecting(false);
    }
  };

  const handleDisconnect = async () => {
    setConnecting(true);
    try {
      await disconnect();
      await loadConnectionStatus();
      toast({
        title: t('disconnected'),
        description: t('disconnectedSuccess'),
      });
    } catch (error: any) {
      toast({
        title: t('error'),
        description: error.toString(),
        variant: 'destructive',
      });
    } finally {
      setConnecting(false);
    }
  };

  const handleDownloadCore = async () => {
    setDownloading(true);
    try {
      await downloadXrayCore();
      await loadXrayVersion();
      toast({
        title: t('success'),
        description: t('xrayDownloadSuccess'),
      });
    } catch (error: any) {
      toast({
        title: t('downloadFailed'),
        description: error.toString(),
        variant: 'destructive',
      });
    } finally {
      setDownloading(false);
    }
  };

  const handleTestNode = async (nodeId: string, e: React.MouseEvent) => {
    e.stopPropagation();
    try {
      const latency = await testNodeLatency(nodeId, 3000);
      updateNodeLatency(nodeId, latency);
    } catch (error) {
      console.error('Test failed:', error);
    }
  };

  const handleTestAllNodes = async () => {
    setTestingAll(true);
    try {
      const results = await testAllNodes(3000);
      results.forEach(([nodeId, result]) => {
        if ('Ok' in result && result.Ok !== undefined) {
          updateNodeLatency(nodeId, result.Ok);
        }
      });
      toast({
        title: t('success'),
        description: `Tested ${results.length} servers`,
      });
    } catch (error: any) {
      toast({
        title: t('error'),
        description: error.toString(),
        variant: 'destructive',
      });
    } finally {
      setTestingAll(false);
    }
  };

  const filteredNodes = nodes.filter(node => {
    const decodedName = decodeURIComponent(node.name).toLowerCase();
    const query = searchQuery.toLowerCase();
    return decodedName.includes(query) || 
           node.country_code?.toLowerCase().includes(query) ||
           node.country?.toLowerCase().includes(query);
  });

  const getProtocolBadge = (protocol: any) => {
    if (!protocol || !protocol.type) return 'UNKNOWN';
    const type = protocol.type;
    return type.toUpperCase();
  };

  const formatConnectionTime = (connectedAt: string | null): string => {
    if (!connectedAt) return '0:00';
    
    const connected = new Date(connectedAt);
    const now = new Date();
    const seconds = Math.floor((now.getTime() - connected.getTime()) / 1000);
    
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = seconds % 60;
    
    if (hours > 0) {
      return `${hours}:${minutes.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`;
    }
    return `${minutes}:${secs.toString().padStart(2, '0')}`;
  };

  const connectedNode = selectedNode ? nodes.find(n => n.id === selectedNode) : null;

  return (
    <div className="flex h-full bg-gradient-to-br from-slate-950 via-slate-900 to-slate-950 relative overflow-hidden">
      {/* Animated background elements */}
      <div className="absolute inset-0 overflow-hidden pointer-events-none">
        <div className="absolute top-0 -left-4 w-96 h-96 bg-blue-500/10 rounded-full blur-3xl animate-pulse"></div>
        <div className="absolute bottom-0 -right-4 w-96 h-96 bg-cyan-500/10 rounded-full blur-3xl animate-pulse" style={{ animationDelay: '1s' }}></div>
      </div>

      {/* Left Side - Server List */}
      <div className="w-80 border-r border-white/10 flex flex-col backdrop-blur-xl bg-black/20 relative z-10">
        {/* Search and Test All */}
        <div className="p-3 border-b border-white/10 space-y-2">
          <div className="relative">
            <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 w-4 h-4 text-gray-400" />
            <Input
              placeholder={t('searchServers')}
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              className="pl-10 bg-white/5 border-white/10 focus:border-cyan-500/50 focus:ring-cyan-500/20 h-9"
            />
          </div>
          <Button
            onClick={handleTestAllNodes}
            disabled={testingAll || nodes.length === 0}
            variant="outline"
            size="sm"
            className="w-full h-8 text-xs"
          >
            <Zap className="w-3 h-3 mr-1.5" />
            {testingAll ? t('testingAllServers') : t('testAllServers')}
          </Button>
        </div>

        {/* Server List */}
        <div className="flex-1 overflow-y-auto">
          {loading ? (
            <div className="flex items-center justify-center h-full p-6">
              <div className="flex flex-col items-center gap-2">
                <div className="w-6 h-6 border-2 border-cyan-500 border-t-transparent rounded-full animate-spin"></div>
                <p className="text-gray-400 text-sm">{t('loading')}</p>
              </div>
            </div>
          ) : filteredNodes.length === 0 ? (
            <div className="flex flex-col items-center justify-center h-full p-6 text-center">
              <AlertCircle className="w-10 h-10 text-gray-500 mb-2" />
              <p className="text-gray-400 text-sm mb-1">{t('noServersFound')}</p>
              <p className="text-xs text-gray-500">
                {nodes.length === 0 
                  ? t('addSubscription')
                  : t('tryDifferentSearch')}
              </p>
            </div>
          ) : (
            <div className="divide-y divide-white/5">
              {filteredNodes.map((node) => {
                if (!node || !node.protocol) {
                  return null;
                }
                
                const isSelected = selectedNode === node.id;
                const isConnected = status?.connected && isSelected;
                // Always try to extract country code - first from node, then from name
                const countryCode = node.country_code || extractCountryFromName(node.name);
                const decodedName = decodeURIComponent(node.name);
                
                console.log(`[Dashboard] Node: ${decodedName}, node.country_code: ${node.country_code}, extracted: ${extractCountryFromName(node.name)}, final: ${countryCode}`);
                
                return (
                  <button
                    key={node.id}
                    onClick={() => {
                      setSelectedNode(node.id);
                      // If connected and selecting different server, auto-reconnect
                      if (status?.connected && selectedNode !== node.id) {
                        handleConnect(node.id);
                      }
                    }}
                    className={cn(
                      'w-full p-2.5 flex items-center gap-2.5 transition-all text-left hover:bg-white/5',
                      isSelected && 'bg-gradient-to-r from-cyan-500/20 to-blue-500/20 border-l-2 border-cyan-500'
                    )}
                  >
                    {/* Flag - SVG icon */}
                    {countryCode ? (
                      <span 
                        className={`fi fi-${countryCode.toLowerCase()} text-2xl shadow-md rounded`}
                        style={{ width: '40px', height: '24px', display: 'flex', alignItems: 'center', justifyContent: 'center' }}
                      />
                    ) : (
                      <div className="flex items-center justify-center w-10 h-6 rounded text-xs font-bold bg-gradient-to-br from-gray-500 to-gray-600 text-white shadow-md">
                        🌐
                      </div>
                    )}

                    {/* Info */}
                    <div className="flex-1 min-w-0">
                      <div className="flex items-center gap-1.5 mb-0.5">
                        <h3 className="font-medium text-xs truncate text-gray-200">{decodedName}</h3>
                        {isConnected && (
                          <div className="w-1.5 h-1.5 rounded-full bg-green-400 animate-pulse flex-shrink-0 shadow-lg shadow-green-400/50" />
                        )}
                      </div>
                      <div className="flex items-center gap-1.5 text-xs text-gray-400">
                        <span className="px-1 py-0.5 rounded bg-white/10 text-cyan-400 text-[10px]">
                          {getProtocolBadge(node.protocol)}
                        </span>
                        {node.latency ? (
                          <span className={getLatencyColor(node.latency)}>
                            {node.latency}ms
                          </span>
                        ) : (
                          <span>—</span>
                        )}
                      </div>
                    </div>

                    {/* Test Button */}
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        handleTestNode(node.id, e);
                      }}
                      className="p-1.5 hover:bg-white/10 rounded-lg transition-colors"
                      title="Проверить задержку"
                    >
                      <Zap className="w-3.5 h-3.5 text-yellow-400" />
                    </button>
                  </button>
                );
              })}
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="p-2 border-t border-white/10 bg-black/20">
          <div className="text-xs text-gray-400 text-center">
            {nodes.length} {t('servers')}
          </div>
        </div>
      </div>

      {/* Right Side - Connection Control */}
      <div className="flex-1 flex flex-col items-center justify-center p-6 relative z-10">
        {/* Xray Not Installed Warning */}
        {xrayVersion === 'Not installed' && (
          <div className="max-w-md w-full mb-6">
            <div className="p-3 border border-yellow-500/30 bg-yellow-500/10 backdrop-blur-xl rounded-xl shadow-xl">
              <div className="flex items-start gap-2 mb-2">
                <AlertCircle className="w-4 h-4 text-yellow-400 mt-0.5 flex-shrink-0" />
                <div className="flex-1">
                  <p className="text-xs font-medium text-yellow-400 mb-0.5">{t('xrayNotInstalled')}</p>
                  <p className="text-[10px] text-yellow-400/80">{t('downloadXrayDescription')}</p>
                </div>
              </div>
              <Button onClick={handleDownloadCore} disabled={downloading} size="sm" className="w-full bg-yellow-500 hover:bg-yellow-600 text-black h-8 text-xs">
                <Download className="w-3 h-3 mr-1.5" />
                {downloading ? t('downloading') : t('downloadXrayCore')}
              </Button>
            </div>
          </div>
        )}

        {/* Connection Status */}
        <div className="text-center mb-6">
          <div className={cn(
            'inline-flex items-center gap-2 px-4 py-2 rounded-full text-xs font-medium mb-2 backdrop-blur-xl shadow-lg',
            status?.connected 
              ? 'bg-gradient-to-r from-green-500/20 to-emerald-500/20 text-green-400 border border-green-500/30' 
              : 'bg-white/5 text-gray-400 border border-white/10'
          )}>
            <div className={cn(
              'w-2 h-2 rounded-full',
              status?.connected ? 'bg-green-400 shadow-lg shadow-green-400/50 animate-pulse' : 'bg-gray-400'
            )} />
            {status?.connected ? t('connected') : t('disconnected')}
          </div>
          
          {status?.connected && connectedNode && (
            <div className="mt-3">
              <div className="flex items-center justify-center gap-2 mb-1.5">
                {(() => {
                  const countryCode = connectedNode.country_code || extractCountryFromName(connectedNode.name);
                  return countryCode ? (
                    <span 
                      className={`fi fi-${countryCode.toLowerCase()}`}
                      style={{ fontSize: '2rem', lineHeight: 1 }}
                    />
                  ) : (
                    <span className="text-3xl">🌐</span>
                  );
                })()}
                <h2 className="text-lg font-semibold text-gray-200">{decodeURIComponent(connectedNode.name)}</h2>
              </div>
              <div className="flex items-center justify-center gap-1.5 text-xs text-gray-400">
                <Clock className="w-3.5 h-3.5" />
                <span>{formatConnectionTime(status.connected_at)}</span>
              </div>
            </div>
          )}
          
          {!status?.connected && selectedNode && (
            <div className="mt-2">
              <p className="text-gray-400 text-xs">
                {t('selected')}: {nodes.find(n => n.id === selectedNode)?.name ? decodeURIComponent(nodes.find(n => n.id === selectedNode)!.name) : '—'}
              </p>
            </div>
          )}
        </div>

        {/* Large Connection Button */}
        <div className="mb-4">
          {status?.connected ? (
            <button
              onClick={handleDisconnect}
              disabled={connecting}
              className={cn(
                'w-28 h-28 rounded-full flex items-center justify-center transition-all relative group',
                'bg-gradient-to-br from-red-500/20 to-red-600/20 hover:from-red-500/30 hover:to-red-600/30',
                'border-4 border-red-500 shadow-2xl shadow-red-500/30',
                'disabled:opacity-50 disabled:cursor-not-allowed',
                'hover:scale-105 active:scale-95'
              )}
            >
              <div className="absolute inset-0 rounded-full bg-red-500/20 blur-xl group-hover:bg-red-500/30 transition-all"></div>
              <Power className="w-12 h-12 text-red-400 relative z-10" />
            </button>
          ) : (
            <button
              onClick={() => selectedNode && handleConnect(selectedNode)}
              disabled={connecting || !selectedNode || xrayVersion === 'Not installed'}
              className={cn(
                'w-28 h-28 rounded-full flex items-center justify-center transition-all relative group',
                selectedNode && xrayVersion !== 'Not installed'
                  ? 'bg-gradient-to-br from-green-500/20 to-emerald-500/20 hover:from-green-500/30 hover:to-emerald-500/30 border-4 border-green-500 shadow-2xl shadow-green-500/30 hover:scale-105 active:scale-95'
                  : 'bg-white/5 border-4 border-gray-600 opacity-50 cursor-not-allowed'
              )}
            >
              {selectedNode && xrayVersion !== 'Not installed' && (
                <div className="absolute inset-0 rounded-full bg-green-500/20 blur-xl group-hover:bg-green-500/30 transition-all"></div>
              )}
              <Power className={cn(
                'w-12 h-12 relative z-10',
                selectedNode && xrayVersion !== 'Not installed' ? 'text-green-400' : 'text-gray-500'
              )} />
            </button>
          )}
        </div>

        {/* IP Info - Always visible */}
        <div className="p-3 rounded-xl bg-white/5 backdrop-blur-xl border border-white/10">
          {ipInfo ? (
            <>
              <div className="font-mono text-cyan-400 font-semibold text-base text-center">{ipInfo.ip}</div>
              <div className="text-[10px] text-gray-400 mt-0.5 text-center">{ipInfo.city}, {ipInfo.country}</div>
            </>
          ) : (
            <div className="text-xs text-gray-500 text-center">Loading IP...</div>
          )}
        </div>

        {/* Instructions */}
        {!status?.connected && !selectedNode && (
          <p className="text-gray-400 text-xs text-center max-w-xs mt-4">
            {t('selectServer')}
          </p>
        )}
      </div>
    </div>
  );
}
