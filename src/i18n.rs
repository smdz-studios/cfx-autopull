use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[repr(usize)]
pub enum Language {
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "pt-br")]
    PtBr,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "nl")]
    Nl,
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "tr")]
    Tr,
    #[serde(rename = "ru")]
    Ru,
    #[default]
    #[serde(rename = "en", other)]
    En,
}

impl Language {
    pub const ALL: [Self; 11] = [Self::En, Self::Es, Self::De, Self::Fr, Self::Pt, Self::PtBr, Self::It, Self::Nl, Self::Pl, Self::Tr, Self::Ru];

    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
            Self::De => "Deutsch",
            Self::Fr => "Français",
            Self::Pt => "Português",
            Self::PtBr => "Português (Brasil)",
            Self::It => "Italiano",
            Self::Nl => "Nederlands",
            Self::Pl => "Polski",
            Self::Tr => "Türkçe",
            Self::Ru => "Русский",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::En => 0,
            Self::Es => 1,
            Self::De => 2,
            Self::Fr => 3,
            Self::Pt => 4,
            Self::PtBr => 5,
            Self::It => 6,
            Self::Nl => 7,
            Self::Pl => 8,
            Self::Tr => 9,
            Self::Ru => 10,
        }
    }

    pub fn text(self, key: &'static str) -> &'static str {
        let translations = match key {
            "Enter the RCON address" => ["Enter the RCON address", "Introduce la dirección RCON", "RCON-Adresse eingeben", "Saisissez l’adresse RCON", "Introduza o endereço RCON", "Insira o endereço RCON", "Inserisci l’indirizzo RCON", "Voer het RCON-adres in", "Wpisz adres RCON", "RCON adresini girin", "Введите адрес RCON"],
            "Invalid RCON address" => ["Invalid RCON address", "Dirección RCON inválida", "Ungültige RCON-Adresse", "Adresse RCON invalide", "Endereço RCON inválido", "Endereço RCON inválido", "Indirizzo RCON non valido", "Ongeldig RCON-adres", "Nieprawidłowy adres RCON", "Geçersiz RCON adresi", "Неверный адрес RCON"],
            "Enter the RCON password" => ["Enter the RCON password", "Introduce la contraseña RCON", "RCON-Passwort eingeben", "Saisissez le mot de passe RCON", "Introduza a palavra-passe RCON", "Insira a senha RCON", "Inserisci la password RCON", "Voer het RCON-wachtwoord in", "Wpisz hasło RCON", "RCON parolasını girin", "Введите пароль RCON"],
            "RCON password cannot contain spaces or control characters" => ["RCON password cannot contain spaces or control characters", "La contraseña RCON no puede contener espacios ni caracteres de control", "Das RCON-Passwort darf keine Leer- oder Steuerzeichen enthalten", "Le mot de passe RCON ne peut contenir ni espaces ni caractères de contrôle", "A palavra-passe RCON não pode conter espaços nem caracteres de controlo", "A senha RCON não pode conter espaços nem caracteres de controle", "La password RCON non può contenere spazi o caratteri di controllo", "Het RCON-wachtwoord mag geen spaties of stuurtekens bevatten", "Hasło RCON nie może zawierać spacji ani znaków sterujących", "RCON parolası boşluk veya kontrol karakteri içeremez", "Пароль RCON не должен содержать пробелы или управляющие символы"],
            "Invalid RCON configuration" => ["Invalid RCON configuration", "Configuración RCON inválida", "Ungültige RCON-Konfiguration", "Configuration RCON invalide", "Configuração RCON inválida", "Configuração RCON inválida", "Configurazione RCON non valida", "Ongeldige RCON-configuratie", "Nieprawidłowa konfiguracja RCON", "Geçersiz RCON yapılandırması", "Неверная конфигурация RCON"],
            "RCON authentication rejected" => ["RCON authentication rejected", "Contraseña RCON rechazada", "RCON-Authentifizierung abgelehnt", "Authentification RCON refusée", "Autenticação RCON rejeitada", "Autenticação RCON rejeitada", "Autenticazione RCON rifiutata", "RCON-authenticatie geweigerd", "Uwierzytelnianie RCON odrzucone", "RCON kimlik doğrulaması reddedildi", "Ошибка аутентификации RCON"],
            "RCON disabled on server" => ["RCON disabled on server", "RCON desactivado en el servidor", "RCON auf dem Server deaktiviert", "RCON désactivé sur le serveur", "RCON desativado no servidor", "RCON desativado no servidor", "RCON disattivato sul server", "RCON uitgeschakeld op de server", "RCON wyłączony na serwerze", "RCON sunucuda devre dışı", "RCON отключён на сервере"],
            "Test RCON" => ["Test RCON", "Probar RCON", "RCON testen", "Tester RCON", "Testar RCON", "Testar RCON", "Verifica RCON", "RCON testen", "Testuj RCON", "RCON test et", "Проверить RCON"],
            "Windows startup" => ["Windows startup", "Inicio de Windows", "Windows-Start", "Démarrage Windows", "Arranque do Windows", "Inicialização do Windows", "Avvio di Windows", "Windows-opstart", "Uruchamianie Windows", "Windows başlangıcı", "Запуск Windows"],
            "Start with Windows" => ["Start with Windows", "Iniciar con Windows", "Mit Windows starten", "Démarrer avec Windows", "Iniciar com o Windows", "Iniciar com o Windows", "Avvia con Windows", "Starten met Windows", "Uruchamiaj z Windows", "Windows ile başlat", "Запускать с Windows"],
            "Start minimized" => ["Start minimized", "Iniciar minimizado", "Minimiert starten", "Démarrer réduit", "Iniciar minimizado", "Iniciar minimizado", "Avvia ridotto a icona", "Geminimaliseerd starten", "Uruchamiaj zminimalizowany", "Simge durumunda başlat", "Запускать свёрнутым"],
            "Automatic sync continues when minimized if enabled." => ["Automatic sync continues when minimized if enabled.", "La sincronización automática continúa al minimizar si está activada.", "Die automatische Synchronisierung läuft minimiert weiter, wenn aktiviert.", "La synchronisation automatique continue en mode réduit si elle est activée.", "A sincronização automática continua quando minimizado, se ativa.", "A sincronização automática continua quando minimizado, se ativada.", "La sincronizzazione automatica continua se attiva, anche da ridotto a icona.", "Automatisch synchroniseren gaat door bij minimaliseren indien ingeschakeld.", "Automatyczna synchronizacja działa po zminimalizowaniu, jeśli jest włączona.", "Otomatik eşitleme etkinse simge durumunda da devam eder.", "Автосинхронизация продолжается в свёрнутом режиме, если включена."],
            "Sync resource" => ["Sync resource", "Sincronizar recurso", "Ressource synchronisieren", "Synchroniser la ressource", "Sincronizar recurso", "Sincronizar recurso", "Sincronizza risorsa", "Resource synchroniseren", "Synchronizuj zasób", "Kaynağı eşitle", "Синхронизировать ресурс"],
            "Not configured" => ["Not configured", "Sin configurar", "Nicht konfiguriert", "Non configuré", "Não configurado", "Não configurado", "Non configurato", "Niet geconfigureerd", "Nie skonfigurowano", "Yapılandırılmadı", "Не настроено"],
            "Checking RCON" => ["Checking RCON", "Comprobando RCON", "RCON wird geprüft", "Vérification RCON", "A verificar RCON", "Verificando RCON", "Verifica RCON", "RCON controleren", "Sprawdzanie RCON", "RCON denetleniyor", "Проверка RCON"],
            "RCON connected" => ["RCON connected", "RCON conectado", "RCON verbunden", "RCON connecté", "RCON ligado", "RCON conectado", "RCON connesso", "RCON verbonden", "RCON połączony", "RCON bağlı", "RCON подключён"],
            "RCON unavailable" => ["RCON unavailable", "RCON no disponible", "RCON nicht verfügbar", "RCON indisponible", "RCON indisponível", "RCON indisponível", "RCON non disponibile", "RCON niet beschikbaar", "RCON niedostępny", "RCON kullanılamıyor", "RCON недоступен"],
            "RCON checked every 30 seconds" => ["RCON checked every 30 seconds", "RCON comprobado cada 30 segundos", "RCON wird alle 30 Sekunden geprüft", "RCON vérifié toutes les 30 secondes", "RCON verificado a cada 30 segundos", "RCON verificado a cada 30 segundos", "RCON verificato ogni 30 secondi", "RCON elke 30 seconden gecontroleerd", "RCON sprawdzany co 30 sekund", "RCON her 30 saniyede denetlenir", "RCON проверяется каждые 30 секунд"],
            "Settings" => ["Settings", "Ajustes", "Einstellungen", "Paramètres", "Definições", "Configurações", "Impostazioni", "Instellingen", "Ustawienia", "Ayarlar", "Настройки"],
            "Appearance" => ["Appearance", "Apariencia", "Darstellung", "Apparence", "Aparência", "Aparência", "Aspetto", "Weergave", "Wygląd", "Görünüm", "Внешний вид"],
            "Choose your preferred language" => ["Choose your preferred language", "Elige tu idioma preferido", "Wähle deine bevorzugte Sprache", "Choisissez votre langue préférée", "Escolha o seu idioma", "Escolha seu idioma", "Scegli la lingua preferita", "Kies je voorkeurstaal", "Wybierz preferowany język", "Tercih ettiğiniz dili seçin", "Выберите предпочитаемый язык"],
            "Language" => ["Language", "Idioma", "Sprache", "Langue", "Idioma", "Idioma", "Lingua", "Taal", "Język", "Dil", "Язык"],
            "Dark mode" => ["Dark mode", "Modo oscuro", "Dunkelmodus", "Mode sombre", "Modo escuro", "Modo escuro", "Tema scuro", "Donkere modus", "Tryb ciemny", "Koyu tema", "Тёмная тема"],
            "Credits" => ["Credits", "Créditos", "Mitwirkende", "Crédits", "Créditos", "Créditos", "Crediti", "Credits", "Autorzy", "Katkıda bulunanlar", "Авторы"],
            "Activity" => ["Activity", "Actividad", "Aktivität", "Activité", "Atividade", "Atividade", "Attività", "Activiteit", "Aktywność", "Etkinlik", "Активность"],
            "Clear" => ["Clear", "Limpiar", "Leeren", "Effacer", "Limpar", "Limpar", "Cancella", "Wissen", "Wyczyść", "Temizle", "Очистить"],
            "Automatic sync" => ["Automatic sync", "Sincronización automática", "Automatische Synchronisierung", "Synchronisation automatique", "Sincronização automática", "Sincronização automática", "Sincronizzazione automatica", "Automatisch synchroniseren", "Automatyczna synchronizacja", "Otomatik eşitleme", "Автосинхронизация"],
            "Sync now" => ["Sync now", "Sincronizar ahora", "Jetzt synchronisieren", "Synchroniser maintenant", "Sincronizar agora", "Sincronizar agora", "Sincronizza ora", "Nu synchroniseren", "Synchronizuj teraz", "Şimdi eşitle", "Синхронизировать"],
            "Working..." => ["Working...", "Procesando...", "Wird ausgeführt...", "En cours...", "A processar...", "Processando...", "In corso...", "Bezig...", "Przetwarzanie...", "İşleniyor...", "Выполняется..."],
            "Monitoring" => ["Monitoring", "Monitorizando", "Überwachung aktiv", "Surveillance active", "A monitorizar", "Monitorando", "Monitoraggio attivo", "Actief", "Monitorowanie", "İzleniyor", "Мониторинг"],
            "Paused" => ["Paused", "En pausa", "Pausiert", "En pause", "Em pausa", "Pausado", "In pausa", "Gepauzeerd", "Wstrzymano", "Duraklatıldı", "Пауза"],
            "Development server" => ["Development server", "Servidor de desarrollo", "Entwicklungsserver", "Serveur de développement", "Servidor de desenvolvimento", "Servidor de desenvolvimento", "Server di sviluppo", "Ontwikkelserver", "Serwer deweloperski", "Geliştirme sunucusu", "Сервер разработки"],
            "RCON endpoint" => ["RCON endpoint", "Dirección RCON", "RCON-Adresse", "Adresse RCON", "Endereço RCON", "Endereço RCON", "Indirizzo RCON", "RCON-adres", "Adres RCON", "RCON adresi", "Адрес RCON"],
            "Password" => ["Password", "Contraseña", "Passwort", "Mot de passe", "Palavra-passe", "Senha", "Password", "Wachtwoord", "Hasło", "Parola", "Пароль"],
            "Settings are saved automatically. RCON passwords are protected by Windows DPAPI. Use localhost or a private network." => ["Settings are saved automatically. RCON passwords are protected by Windows DPAPI. Use localhost or a private network.", "Los ajustes se guardan automáticamente. Windows DPAPI protege la contraseña RCON. Utiliza localhost o una red privada.", "Einstellungen werden automatisch gespeichert. Windows DPAPI schützt das RCON-Passwort. Verwende localhost oder ein privates Netzwerk.", "Les réglages sont enregistrés automatiquement. Windows DPAPI protège le mot de passe RCON. Utilisez localhost ou un réseau privé.", "As definições são guardadas automaticamente. O Windows DPAPI protege a palavra-passe RCON. Utilize localhost ou uma rede privada.", "As configurações são salvas automaticamente. O Windows DPAPI protege a senha RCON. Use localhost ou uma rede privada.", "Le impostazioni vengono salvate automaticamente. Windows DPAPI protegge la password RCON. Usa localhost o una rete privata.", "Instellingen worden automatisch opgeslagen. Windows DPAPI beveiligt het RCON-wachtwoord. Gebruik localhost of een privénetwerk.", "Ustawienia są zapisywane automatycznie. Windows DPAPI chroni hasło RCON. Używaj localhost lub sieci prywatnej.", "Ayarlar otomatik kaydedilir. Windows DPAPI, RCON parolasını korur. Localhost veya özel ağ kullanın.", "Настройки сохраняются автоматически. Windows DPAPI защищает пароль RCON. Используйте localhost или частную сеть."],
            "Interval (seconds)" => ["Interval (seconds)", "Intervalo (segundos)", "Intervall (Sekunden)", "Intervalle (secondes)", "Intervalo (segundos)", "Intervalo (segundos)", "Intervallo (secondi)", "Interval (seconden)", "Interwał (sekundy)", "Aralık (saniye)", "Интервал (секунды)"],
            "Save settings" => ["Save settings", "Guardar ajustes", "Einstellungen speichern", "Enregistrer les réglages", "Guardar definições", "Salvar configurações", "Salva impostazioni", "Instellingen opslaan", "Zapisz ustawienia", "Ayarları kaydet", "Сохранить настройки"],
            "Repositories" => ["Repositories", "Repositorios", "Repositorys", "Dépôts", "Repositórios", "Repositórios", "Repository", "Repository's", "Repozytoria", "Depolar", "Репозитории"],
            "+ Add repository" => ["+ Add repository", "+ Añadir repositorio", "+ Repository hinzufügen", "+ Ajouter un dépôt", "+ Adicionar repositório", "+ Adicionar repositório", "+ Aggiungi repository", "+ Repository toevoegen", "+ Dodaj repozytorium", "+ Depo ekle", "+ Добавить репозиторий"],
            "Monitor" => ["Monitor", "Monitorizar", "Überwachen", "Surveiller", "Monitorizar", "Monitorar", "Monitora", "Volgen", "Monitoruj", "İzle", "Отслеживать"],
            "Auto deploy" => ["Auto deploy", "Despliegue automático", "Automatische Bereitstellung", "Déploiement automatique", "Implementação automática", "Implantação automática", "Distribuzione automatica", "Automatisch implementeren", "Automatyczne wdrożenie", "Otomatik dağıtım", "Авторазвёртывание"],
            "Deploy only" => ["Deploy only", "Solo desplegar", "Nur bereitstellen", "Déployer uniquement", "Apenas implementar", "Apenas implantar", "Solo distribuzione", "Alleen implementeren", "Tylko wdrożenie", "Yalnızca dağıt", "Только развёртывание"],
            "Remove" => ["Remove", "Eliminar", "Entfernen", "Supprimer", "Remover", "Remover", "Rimuovi", "Verwijderen", "Usuń", "Kaldır", "Удалить"],
            "Local root" => ["Local root", "Ruta local", "Lokaler Stammordner", "Racine locale", "Pasta local", "Pasta local", "Percorso locale", "Lokale hoofdmap", "Katalog lokalny", "Yerel kök dizin", "Локальный путь"],
            "Branch" => ["Branch", "Rama", "Branch", "Branche", "Ramo", "Branch", "Ramo", "Branch", "Gałąź", "Dal", "Ветка"],
            "Resource" => ["Resource", "Recurso", "Ressource", "Ressource", "Recurso", "Recurso", "Risorsa", "Resource", "Zasób", "Kaynak", "Ресурс"],
            "Version" => ["Version", "Versión", "Version", "Version", "Versão", "Versão", "Versione", "Versie", "Wersja", "Sürüm", "Версия"],
            "Developed and maintained by" => ["Developed and maintained by", "Desarrollado y mantenido por", "Entwickelt und gepflegt von", "Développé et maintenu par", "Desenvolvido e mantido por", "Desenvolvido e mantido por", "Sviluppato e mantenuto da", "Ontwikkeld en onderhouden door", "Opracowane i utrzymywane przez", "Geliştiren ve sürdüren", "Разработка и поддержка"],
            "Community & support" => ["Community & support", "Comunidad y soporte", "Community und Support", "Communauté et assistance", "Comunidade e suporte", "Comunidade e suporte", "Community e supporto", "Community en ondersteuning", "Społeczność i wsparcie", "Topluluk ve destek", "Сообщество и поддержка"],
            "Join our Discord" => ["Join our Discord", "Únete a nuestro Discord", "Tritt unserem Discord bei", "Rejoindre notre Discord", "Junta-te ao nosso Discord", "Entre no nosso Discord", "Unisciti al nostro Discord", "Word lid van onze Discord", "Dołącz do naszego Discorda", "Discord sunucumuza katıl", "Наш Discord"],
            "FiveM & RedM resources" => ["FiveM & RedM resources", "Recursos de FiveM y RedM", "FiveM- und RedM-Ressourcen", "Ressources FiveM et RedM", "Recursos FiveM e RedM", "Recursos FiveM e RedM", "Risorse FiveM e RedM", "FiveM- en RedM-resources", "Zasoby FiveM i RedM", "FiveM ve RedM kaynakları", "Ресурсы FiveM и RedM"],
            "Visit our official store" => ["Visit our official store", "Visita nuestra tienda oficial", "Besuche unseren offiziellen Shop", "Visiter notre boutique officielle", "Visita a nossa loja oficial", "Visite nossa loja oficial", "Visita il nostro negozio ufficiale", "Bezoek onze officiële winkel", "Odwiedź nasz oficjalny sklep", "Resmî mağazamızı ziyaret et", "Наш официальный магазин"],
            "Official website" => ["Official website", "Web oficial", "Offizielle Website", "Site officiel", "Site oficial", "Site oficial", "Sito ufficiale", "Officiële website", "Oficjalna strona", "Resmî web sitesi", "Официальный сайт"],
            "GitHub repository" => ["GitHub repository", "Repositorio de GitHub", "GitHub-Repository", "Dépôt GitHub", "Repositório GitHub", "Repositório GitHub", "Repository GitHub", "GitHub-repository", "Repozytorium GitHub", "GitHub deposu", "Репозиторий GitHub"],
            "Copyright © 2026 SMDZ Studios. All rights reserved." => ["Copyright © 2026 SMDZ Studios. All rights reserved.", "Copyright © 2026 SMDZ Studios. Todos los derechos reservados.", "Copyright © 2026 SMDZ Studios. Alle Rechte vorbehalten.", "Copyright © 2026 SMDZ Studios. Tous droits réservés.", "Copyright © 2026 SMDZ Studios. Todos os direitos reservados.", "Copyright © 2026 SMDZ Studios. Todos os direitos reservados.", "Copyright © 2026 SMDZ Studios. Tutti i diritti riservati.", "Copyright © 2026 SMDZ Studios. Alle rechten voorbehouden.", "Copyright © 2026 SMDZ Studios. Wszelkie prawa zastrzeżone.", "Copyright © 2026 SMDZ Studios. Tüm hakları saklıdır.", "Copyright © 2026 SMDZ Studios. Все права защищены."],
            "Proprietary freeware. Not affiliated with Cfx.re or Rockstar Games." => ["Proprietary freeware. Not affiliated with Cfx.re or Rockstar Games.", "Software propietario gratuito. Sin afiliación a Cfx.re ni Rockstar Games.", "Proprietäre Freeware. Nicht mit Cfx.re oder Rockstar Games verbunden.", "Logiciel propriétaire gratuit. Sans affiliation à Cfx.re ou Rockstar Games.", "Software proprietário gratuito. Sem afiliação à Cfx.re ou Rockstar Games.", "Software proprietário gratuito. Sem vínculo com Cfx.re ou Rockstar Games.", "Software proprietario gratuito. Non affiliato a Cfx.re o Rockstar Games.", "Gratis propriëtaire software. Niet verbonden aan Cfx.re of Rockstar Games.", "Bezpłatne oprogramowanie własnościowe. Bez powiązań z Cfx.re lub Rockstar Games.", "Ücretsiz, özel mülkiyetli yazılım. Cfx.re veya Rockstar Games ile bağlantılı değildir.", "Бесплатное проприетарное ПО. Не связано с Cfx.re или Rockstar Games."],
            _ => return key,
        };
        translations[self.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn language_round_trip_and_fallback() {
        for language in Language::ALL {
            let encoded = serde_json::to_string(&language).unwrap();
            assert!(serde_json::from_str::<Language>(&encoded).unwrap() == language);
            assert!(!language.text("Language").is_empty());
        }
        assert!(serde_json::from_str::<Language>("\"unknown\"").unwrap() == Language::En);
        assert_eq!(Language::Es.text("Save settings"), "Guardar ajustes");
        assert_eq!(Language::Es.text("unknown"), "unknown");
    }
}
