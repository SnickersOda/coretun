import { useLanguageStore } from '@/store/useLanguageStore';
import { t as translate, TranslationKey } from '@/lib/i18n';

export function useTranslation() {
  const { language } = useLanguageStore();
  
  const t = (key: TranslationKey) => translate(key, language);
  
  return { t, language };
}
