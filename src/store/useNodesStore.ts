import { create } from 'zustand';
import { ProxyNode } from '@/lib/api';

interface NodesStore {
  nodes: ProxyNode[];
  filteredNodes: ProxyNode[];
  searchQuery: string;
  protocolFilter: string | null;
  sortBy: 'name' | 'latency' | 'protocol' | 'country';
  setNodes: (nodes: ProxyNode[]) => void;
  setSearchQuery: (query: string) => void;
  setProtocolFilter: (protocol: string | null) => void;
  setSortBy: (sortBy: 'name' | 'latency' | 'protocol' | 'country') => void;
  updateNodeLatency: (nodeId: string, latency: number) => void;
}

export const useNodesStore = create<NodesStore>((set, get) => ({
  nodes: [],
  filteredNodes: [],
  searchQuery: '',
  protocolFilter: null,
  sortBy: 'name',

  setNodes: (nodes) => {
    set({ nodes });
    applyFilters(get);
  },

  setSearchQuery: (query) => {
    set({ searchQuery: query });
    applyFilters(get);
  },

  setProtocolFilter: (protocol) => {
    set({ protocolFilter: protocol });
    applyFilters(get);
  },

  setSortBy: (sortBy) => {
    set({ sortBy });
    applyFilters(get);
  },

  updateNodeLatency: (nodeId, latency) => {
    const nodes = get().nodes.map((node) =>
      node.id === nodeId ? { ...node, latency } : node
    );
    set({ nodes });
    applyFilters(get);
  },
}));

function applyFilters(get: () => NodesStore) {
  const { nodes, searchQuery, protocolFilter, sortBy } = get();

  let filtered = [...nodes];

  // Apply search
  if (searchQuery) {
    const query = searchQuery.toLowerCase();
    filtered = filtered.filter(
      (node) =>
        node.name.toLowerCase().includes(query) ||
        node.protocol.type?.toLowerCase().includes(query) ||
        node.country?.toLowerCase().includes(query)
    );
  }

  // Apply protocol filter
  if (protocolFilter) {
    filtered = filtered.filter((node) => node.protocol.type === protocolFilter);
  }

  // Apply sorting
  filtered.sort((a, b) => {
    switch (sortBy) {
      case 'name':
        return a.name.localeCompare(b.name);
      case 'latency':
        if (!a.latency && !b.latency) return 0;
        if (!a.latency) return 1;
        if (!b.latency) return -1;
        return a.latency - b.latency;
      case 'protocol':
        return (a.protocol.type || '').localeCompare(b.protocol.type || '');
      case 'country':
        return (a.country || '').localeCompare(b.country || '');
      default:
        return 0;
    }
  });

  get().filteredNodes = filtered;
}
