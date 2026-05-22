import { type ClassValue, clsx } from 'clsx';
import { twMerge } from 'tailwind-merge';

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return `${(bytes / Math.pow(k, i)).toFixed(2)} ${sizes[i]}`;
}

export function formatSpeed(bytesPerSecond: number): string {
  return `${formatBytes(bytesPerSecond)}/s`;
}

export function formatDuration(seconds: number): string {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = seconds % 60;
  
  if (hours > 0) {
    return `${hours}h ${minutes}m ${secs}s`;
  } else if (minutes > 0) {
    return `${minutes}m ${secs}s`;
  } else {
    return `${secs}s`;
  }
}

export function getLatencyColor(latency: number | null): string {
  if (!latency) return 'text-gray-500';
  if (latency < 200) return 'text-green-500';
  if (latency < 500) return 'text-yellow-500';
  return 'text-red-500';
}

export function getCountryFlag(countryCode: string | null): string {
  // Just return the country code as text - emoji flags don't render properly on Windows
  if (!countryCode || countryCode === 'XX') return '🌐';
  return countryCode.toUpperCase();
}

export function extractCountryFromName(name: string): string | null {
  // Decode URL-encoded name first
  let decodedName = name;
  try {
    decodedName = decodeURIComponent(name);
  } catch (e) {
    // If decode fails, use original
  }
  
  const upperName = decodedName.toUpperCase();
  
  console.log('[Flag Parser] Input:', name);
  console.log('[Flag Parser] Decoded:', decodedName);
  
  // FIRST: Try to extract country code from flag emoji
  // Flag emojis are regional indicator symbols (U+1F1E6 to U+1F1FF)
  // Example: 🇷🇺 = RU, 🇩🇪 = DE
  const flagMatch = decodedName.match(/[\u{1F1E6}-\u{1F1FF}]{2}/gu);
  
  if (flagMatch && flagMatch.length > 0) {
    const flag = flagMatch[0];
    console.log('[Flag Parser] Found flag emoji:', flag);
    try {
      // Convert flag emoji to country code
      const chars = Array.from(flag);
      if (chars.length === 2) {
        const codePoints = chars.map(char => {
          const cp = char.codePointAt(0);
          if (cp && cp >= 0x1F1E6 && cp <= 0x1F1FF) {
            // Convert regional indicator to letter (A-Z)
            return String.fromCharCode(cp - 0x1F1E6 + 65);
          }
          return '';
        });
        
        const countryCode = codePoints.join('');
        console.log('[Flag Parser] Extracted from emoji:', countryCode);
        
        if (countryCode.length === 2 && /^[A-Z]{2}$/.test(countryCode)) {
          return countryCode === 'UK' ? 'GB' : countryCode;
        }
      }
    } catch (e) {
      console.error('[Flag Parser] Error parsing emoji:', e);
    }
  }
  
  console.log('[Flag Parser] No flag emoji, trying text codes...');
  
  // SECOND: List of valid country codes
  const validCodes = [
    'US', 'RU', 'DE', 'FR', 'NL', 'ES', 'CA', 'JP', 'KR', 'CN', 'SG', 'TR', 'PL', 'UA', 
    'GB', 'UK', 'IT', 'BR', 'AU', 'IN', 'HK', 'TW', 'SE', 'NO', 'FI', 'DK', 'CH', 'AT', 
    'BE', 'CZ', 'IE', 'PT', 'GR', 'RO', 'HU', 'BG', 'HR', 'SK', 'SI', 'LT', 'LV', 'EE', 
    'IS', 'LU', 'MT', 'CY', 'MX', 'AR', 'CL', 'CO', 'PE', 'VE', 'ZA', 'EG', 'NG', 'KE',
    'TH', 'VN', 'ID', 'MY', 'PH', 'BD', 'PK', 'IR', 'IQ', 'SA', 'AE', 'IL', 'JO', 'LB'
  ];
  
  // Try to find any 2-letter code from the list in the name
  for (const code of validCodes) {
    // Check if code appears as a word (with word boundaries or at start/end)
    const patterns = [
      new RegExp(`^${code}\\s`, 'i'),      // At start with space: "RU Авто"
      new RegExp(`^${code}$`, 'i'),        // Entire string: "RU"
      new RegExp(`\\s${code}\\s`, 'i'),    // In middle with spaces: " RU "
      new RegExp(`\\s${code}$`, 'i'),      // At end with space: " RU"
    ];
    
    for (const pattern of patterns) {
      if (pattern.test(upperName)) {
        console.log('[Flag Parser] Found code:', code);
        return code === 'UK' ? 'GB' : code;
      }
    }
  }
  
  console.log('[Flag Parser] No code found, trying country names...');
  
  // THIRD: Country name matching
  const countryMap: Record<string, string> = {
    'РОССИЯ': 'RU', 'RUSSIA': 'RU',
    'ГЕРМАНИЯ': 'DE', 'GERMANY': 'DE',
    'ФРАНЦИЯ': 'FR', 'FRANCE': 'FR',
    'НИДЕРЛАНДЫ': 'NL', 'NETHERLANDS': 'NL', 'HOLLAND': 'NL',
    'ИСПАНИЯ': 'ES', 'SPAIN': 'ES',
    'США': 'US', 'USA': 'US', 'UNITED STATES': 'US', 'AMERICA': 'US',
    'КАНАДА': 'CA', 'CANADA': 'CA',
    'ЯПОНИЯ': 'JP', 'JAPAN': 'JP',
    'КОРЕЯ': 'KR', 'KOREA': 'KR',
    'КИТАЙ': 'CN', 'CHINA': 'CN',
    'СИНГАПУР': 'SG', 'SINGAPORE': 'SG',
    'ТУРЦИЯ': 'TR', 'TURKEY': 'TR',
    'ПОЛЬША': 'PL', 'POLAND': 'PL',
    'УКРАИНА': 'UA', 'UKRAINE': 'UA',
    'ВЕЛИКОБРИТАНИЯ': 'GB', 'UNITED KINGDOM': 'GB', 'BRITAIN': 'GB',
    'ИТАЛИЯ': 'IT', 'ITALY': 'IT',
    'БРАЗИЛИЯ': 'BR', 'BRAZIL': 'BR',
    'АВСТРАЛИЯ': 'AU', 'AUSTRALIA': 'AU',
    'ИНДИЯ': 'IN', 'INDIA': 'IN',
    'ГОНКОНГ': 'HK', 'HONG KONG': 'HK',
    'ТАЙВАНЬ': 'TW', 'TAIWAN': 'TW',
  };
  
  for (const [country, code] of Object.entries(countryMap)) {
    if (upperName.includes(country)) {
      console.log('[Flag Parser] Found by name:', country, '→', code);
      return code;
    }
  }
  
  console.log('[Flag Parser] No country found for:', decodedName);
  return null;
}
