// Writes the tables and the texts of a D2R storage to a folder, with CascLib
// (https://github.com/ladislav-zezula/CascLib, MIT). Built and called by extract.sh:
//   casc_extract STORAGE OUT
// Exit code: 0 every file written, 1 otherwise.
#include <cstdio>
#include <filesystem>
#include <fnmatch.h>
#include <fstream>
#include <string>
#include <vector>

#include "CascLib.h"

namespace fs = std::filesystem;

struct Wanted {
    const char *pattern;  // '*' stands for one level only
    const char *folder;   // folder of OUT that receives the files
};

static const Wanted WANTED[] = {
    {"data:data/global/excel/*.txt", "excel"},
    {"data:data/global/excel/base/*.txt", "excel/base"},
    {"data:data/local/lng/strings/*.json", "strings"},
};

struct Entry {
    std::string name;
    fs::path target;
    unsigned long long size;
};

static bool write_file(HANDLE storage, const Entry &entry) {
    HANDLE file;
    if (!CascOpenFile(storage, entry.name.c_str(), 0, CASC_OPEN_BY_NAME, &file)) {
        fprintf(stderr, "%s: cannot be opened (error %u)\n", entry.name.c_str(), (unsigned)GetCascError());
        return false;
    }
    fs::create_directories(entry.target.parent_path());
    std::ofstream out(entry.target, std::ios::binary);
    std::vector<char> buffer(1 << 16);
    unsigned long long total = 0;
    DWORD read = 0;
    while (CascReadFile(file, buffer.data(), (DWORD)buffer.size(), &read) && read > 0) {
        out.write(buffer.data(), read);
        total += read;
    }
    CascCloseFile(file);
    out.close();
    if (!out || total != entry.size) {
        fprintf(stderr, "%s: %llu bytes written, %llu expected\n", entry.name.c_str(), total, entry.size);
        return false;
    }
    return true;
}

static std::vector<Entry> entries_of(HANDLE storage, const Wanted &wanted, const fs::path &out) {
    std::vector<Entry> entries;
    CASC_FIND_DATA data;
    HANDLE find = CascFindFirstFile(storage, "*", &data, nullptr);
    if (find == INVALID_HANDLE_VALUE) return entries;
    do {
        std::string path = data.szFileName;
        for (char &c : path)
            if (c == '\\') c = '/';
        if (fnmatch(wanted.pattern, path.c_str(), FNM_PATHNAME | FNM_CASEFOLD) == 0)
            entries.push_back({data.szFileName, out / wanted.folder / path.substr(path.rfind('/') + 1),
                               (unsigned long long)data.FileSize});
    } while (CascFindNextFile(find, &data));
    CascFindClose(find);
    return entries;
}

int main(int argc, char **argv) {
    if (argc != 3) {
        fprintf(stderr, "usage: casc_extract STORAGE OUT\n");
        return 1;
    }
    HANDLE storage;
    if (!CascOpenStorage(argv[1], CASC_LOCALE_ALL, &storage)) {
        fprintf(stderr, "%s: cannot be opened (error %u)\n", argv[1], (unsigned)GetCascError());
        return 1;
    }
    bool ok = true;
    for (const Wanted &wanted : WANTED) {
        std::vector<Entry> entries = entries_of(storage, wanted, argv[2]);
        if (entries.empty()) {
            fprintf(stderr, "%s: no file, the game may have moved them\n", wanted.pattern);
            ok = false;
        }
        for (const Entry &entry : entries) ok = write_file(storage, entry) && ok;
        printf("  %s: %zu files\n", wanted.folder, entries.size());
    }
    CascCloseStorage(storage);
    return ok ? 0 : 1;
}
