import os
import time
import shutil
import zipfile
import stat
import win32gui, win32con

GREEN = "\033[92m"
RED = "\033[91m"
CYAN = "\033[96m"
YELLOW = "\033[93m"
RESET = "\033[0m"
LIGHT_PURPLE = "\033[1;35m"

SCRIPT_DIR = os.getcwd()
MODS_DIR = os.path.join(SCRIPT_DIR, "mods")

if not os.path.exists(MODS_DIR):
    os.makedirs(MODS_DIR)

def is_safe_path(path, base):
    # Checks if a file path is safely within the base directory.
    real_base = os.path.realpath(base)
    real_path = os.path.realpath(path)
    return real_path.startswith(real_base)

def list_installed_mods(mods_dir):
    # Lists and displays all currently installed mods.
    try:
        mods = sorted([name for name in os.listdir(mods_dir) if os.path.isdir(os.path.join(mods_dir, name))])
        if mods:
            print(f"Mods installés :")
            for nb, mod in enumerate(mods):
                print(f"{nb} - {mod}")
            return mods
        else:
            print(f"{YELLOW}[Avertissement]{RESET} Aucun mod installé.")
            return []
    except Exception as e:
        print(f"{RED}[Erreur]{RESET} Impossible de lister les mods : {str(e)}")
        return []

def snipe_files(mod_copy, game_dir):
    # Removes mod files from the game directory.
    if not os.path.exists(mod_copy):
        print(f"{RED}[Erreur]{RESET} Répertoire du mod introuvable.")
        time.sleep(2)
        return False
    
    try:
        deleted_count = 0
        failed_count = 0
        
        for root, dirs, files in os.walk(mod_copy):
            for file in files:
                mod_file_path = os.path.join(root, file)
                rel_path = os.path.relpath(mod_file_path, mod_copy)
                game_file_path = os.path.join(game_dir, rel_path)
                
                if os.path.exists(game_file_path):
                    try:
                        if os.stat(game_file_path).st_mode & stat.S_IREAD:
                            os.chmod(game_file_path, stat.S_IWRITE)
                        os.remove(game_file_path)
                        print(f"{GREEN}[Supprimé]{RESET} {rel_path}")
                        deleted_count += 1
                    except PermissionError:
                        print(f"{RED}[Erreur]{RESET} Permission refusée : {rel_path}")
                        failed_count += 1
                    except Exception as e:
                        print(f"{RED}[Erreur]{RESET} Impossible de supprimer {rel_path} : {str(e)}")
                        failed_count += 1
        
        print(f"{GREEN}[Succès]{RESET} {deleted_count} fichier(s) retiré(s) du jeu.")
        if failed_count > 0:
            print(f"{YELLOW}[Avertissement]{RESET} {failed_count} fichier(s) n'ont pas pu être supprimé(s).")
        time.sleep(2)
        return True
        
    except Exception as e:
        print(f"{RED}[Erreur]{RESET} Impossible de retirer les fichiers du mod : {str(e)}")
        time.sleep(2)
        return False
    
def copy_files(mod_copy_path, game_dir):
    # Copies extracted mod files to the game directory.
    if not os.path.exists(mod_copy_path):
        print(f"{RED}[Erreur]{RESET} Répertoire du mod introuvable.")
        time.sleep(2)
        return False
    
    try:
        files_to_copy = []
        existing_files = []
        
        for root, dirs, files in os.walk(mod_copy_path):
            for file in files:
                mod_file_path = os.path.join(root, file)
                rel_path = os.path.relpath(mod_file_path, mod_copy_path)
                game_file_path = os.path.join(game_dir, rel_path)
                files_to_copy.append((mod_file_path, game_file_path, rel_path))
                if os.path.exists(game_file_path):
                    existing_files.append(rel_path)
        
        if existing_files:
            print(f"{YELLOW}[Avertissement]{RESET} Les fichiers suivants existent déjà et seront écrasés :")
            for f in existing_files[:5]:
                print(f"  - {f}")
            if len(existing_files) > 5:
                print(f"  ... et {len(existing_files) - 5} de plus")
            response = input(f"Continuer ? (o/n) : ").lower()
            if response != 'o':
                print(f"{RED}[Annulé]{RESET} Installation annulée.")
                time.sleep(2)
                return False
        
        for mod_file_path, game_file_path, rel_path in files_to_copy:
            game_file_dir = os.path.dirname(game_file_path)
            if not os.path.exists(game_file_dir):
                os.makedirs(game_file_dir)
            try:
                shutil.copy2(mod_file_path, game_file_path)
                print(f"{CYAN}[Copié]{RESET} {rel_path}")
            except PermissionError:
                print(f"{RED}[Erreur]{RESET} Permission refusée : {rel_path}")
            except Exception as e:
                print(f"{RED}[Erreur]{RESET} Impossible de copier {rel_path} : {str(e)}")
        
        print(f"{GREEN}[Succès]{RESET} Tous les fichiers du mod ont été copiés dans le répertoire du jeu.")
        time.sleep(2)
        return True
        
    except Exception as e:
        print(f"{RED}[Erreur]{RESET} Impossible de copier les fichiers du mod : {str(e)}")
        time.sleep(2)
        return False

def extract_archive(archive):
    # Extracts a zip archive to the mods directory.
    archive_name = os.path.splitext(os.path.basename(archive))[0]
    extract_path = os.path.join(MODS_DIR, archive_name)
    
    if os.path.exists(extract_path):
        print(f"{RED}[Erreur]{RESET} Ce mod est déjà installé.")
        time.sleep(2)
        return False
    
    if not archive.endswith('.zip'):
        print(f"{RED}[Erreur]{RESET} Format d'archive non supporté. Veuillez utiliser le format .zip.")
        time.sleep(2)
        return False
    
    try:
        os.makedirs(extract_path)
        with zipfile.ZipFile(archive, 'r') as zip_ref:
            for name in zip_ref.namelist():
                member_path = os.path.normpath(os.path.join(extract_path, name))
                if not is_safe_path(member_path, extract_path):
                    print(f"{RED}[Erreur]{RESET} L'archive contient un chemin malveillant : {name}")
                    shutil.rmtree(extract_path)
                    return False
            zip_ref.extractall(extract_path)
        print(f"{GREEN}[Succès]{RESET} Archive extraite avec succès.")
        time.sleep(2)
        return True
    except zipfile.BadZipFile:
        print(f"{RED}[Erreur]{RESET} Le fichier n'est pas une archive ZIP valide.")
        time.sleep(2)
        if os.path.exists(extract_path):
            shutil.rmtree(extract_path)
        return False
    except Exception as e:
        print(f"{RED}[Erreur]{RESET} Impossible d'extraire ce fichier : {str(e)}")
        time.sleep(2)
        if os.path.exists(extract_path):
            shutil.rmtree(extract_path)
        return False
    
def select_archives():
    # Opens a file dialog to select mod zip archives.
    filter_str = "Fichiers ZIP\0*.zip\0Tous les fichiers\0*.*\0"
    
    try:
        raw_paths, _, _ = win32gui.GetOpenFileNameW(
            InitialDir=os.getcwd(),
            Flags=win32con.OFN_EXPLORER | win32con.OFN_FILEMUSTEXIST | win32con.OFN_HIDEREADONLY | win32con.OFN_ALLOWMULTISELECT,
            Title='Sélectionner le(s) mod(s) (.zip) - Utilisez Ctrl ou Maj pour la sélection multiple',
            Filter=filter_str,
            MaxFile=65535
        )
        
        if not raw_paths:
            print(f"{RED}[Erreur]{RESET} Aucun fichier sélectionné.")
            time.sleep(2)
            return []

        parts = raw_paths.split('\0')
        if len(parts) == 1:
            return [os.path.abspath(parts[0])]
        else:
            folder = parts[0]
            files = [f for f in parts[1:] if f]
            return [os.path.abspath(os.path.join(folder, f)) for f in files if f.lower().endswith('.zip')]

    except Exception as e:
        print(f"{RED}[Erreur]{RESET} Impossible d'ouvrir la boîte de dialogue : {str(e)}")
        time.sleep(2)
        return []
    
def gui_loop():
    # Runs the main interactive command-line menu.
    while True:
        time.sleep(1)
        os.system('cls' if os.name == 'nt' else 'clear')
        print("==============================")
        print(f"{LIGHT_PURPLE}Gestionnaire de Mods Cyberdeck{RESET}")
        print("==============================")
        print("")
        print("[1] Installer un/des mod(s)")
        print("[2] Désinstaller un mod")
        print("[3] Afficher les mods installés")
        print("[4] Quitter")
        choice = input("-> ")
        
        if choice == "1":
            os.system('cls' if os.name == 'nt' else 'clear')
            archives = select_archives()
            if archives:
                os.system('cls' if os.name == 'nt' else 'clear')
                for chemin_archive in archives:
                    print(f"\n--- Installation de {os.path.basename(chemin_archive)} ---")
                    if extract_archive(chemin_archive):
                        mod_name = os.path.splitext(os.path.basename(chemin_archive))[0]
                        mod_path = os.path.join(MODS_DIR, mod_name)
                        copy_files(mod_path, GAME_DIR)
                input(f"\n{GREEN}[Succès]{RESET} Terminé ! Appuyez sur Entrée pour continuer...")
                os.system('cls' if os.name == 'nt' else 'clear')

        if choice == "2":
            while True:
                os.system('cls' if os.name == 'nt' else 'clear')
                mods = list_installed_mods(MODS_DIR)
                if not mods:
                    input(f"{YELLOW}Appuyez sur Entrée pour retourner au menu principal...{RESET}")
                    break

                print("\n[x] Retour au menu principal")
                mod_input = input("Entrez le numéro du mod à désinstaller (ou 'x' pour retourner) : ").strip().lower()

                if mod_input == "x":
                    break

                if mod_input.isdigit():
                    mod_index = int(mod_input)
                    if 0 <= mod_index < len(mods):
                        os.system('cls' if os.name == 'nt' else 'clear')
                        mod_path = os.path.join(MODS_DIR, mods[mod_index])
                        snipe_files(mod_path, GAME_DIR)
                        try:
                            shutil.rmtree(mod_path)
                            print(f"{GREEN}[Succès]{RESET} Mod désinstallé.")
                        except Exception as e:
                            print(f"{RED}[Erreur]{RESET} Impossible de supprimer le répertoire du mod : {str(e)}")
                        
                        input(f"\nAppuyez sur Entrée pour continuer...") 
                        os.system('cls' if os.name == 'nt' else 'clear')
                    else:
                        print(f"{RED}[Erreur]{RESET} Numéro invalide. Veuillez sélectionner une option valide.")
                        time.sleep(2)
                else:
                    print(f"{RED}[Erreur]{RESET} Saisie invalide. Veuillez entrer un numéro valide ou 'x'.")
                    time.sleep(2)

        if choice == "3":
            os.system('cls' if os.name == 'nt' else 'clear')
            list_installed_mods(MODS_DIR)
            input(f"\nAppuyez sur Entrée pour continuer...")

        if choice == "4":
            print(f"{YELLOW}Fermeture du gestionnaire de mods Cyberdeck.{RESET}")
            time.sleep(1)
            os._exit(0)

        if choice not in ["1", "2", "3", "4"]:
            print(f"{RED}[Erreur]{RESET} Choix invalide. Veuillez sélectionner une option valide.")
            time.sleep(2)

def save_path_to_file(content):
    # Saves the game directory path to a text file.
    file_path = os.path.join(SCRIPT_DIR, "path.txt")
    try:
        with open(file_path, "w", encoding="utf-8") as f:
            f.write(str(content))
        return True
    except Exception as e:
        print(f"{RED}[Error]{RESET} Impossible d'enregistrer le chemin : {str(e)}")
        return False

def load_path_from_file():
    # Loads the saved game directory path from a text file.
    file_path = os.path.join(SCRIPT_DIR, "path.txt")
    
    if not os.path.isfile(file_path):
        return None
        
    try:
        with open(file_path, "r", encoding="utf-8") as f:
            return f.read().strip()
    except Exception as e:
        print(f"{RED}[Error]{RESET} Impossible de lire le fichier de chemin : {str(e)}")
        return None

if __name__ == "__main__":
    saved_path = load_path_from_file()
    GAME_DIR = None

    if saved_path and os.path.exists(saved_path):
        print(f"{CYAN}Répertoire actuel du jeu :{RESET} {saved_path}")
        yn_path = input("Voulez-vous modifier le chemin du jeu ? (o/N) : ").strip().lower()
        if yn_path != 'o':
            GAME_DIR = saved_path

    if not GAME_DIR:
        GAME_DIR = input("Veuillez indiquer le chemin du répertoire de votre jeu : ").strip('\"\'')
        while not os.path.exists(GAME_DIR):
            print(f"{RED}[Erreur] Le chemin spécifié n'existe pas. Veuillez réessayer.{RESET}")
            GAME_DIR = input("Veuillez indiquer le chemin du répertoire de votre jeu : ").strip('\"\'')
        
        save_path_to_file(GAME_DIR)

    gui_loop()
