"""Reads the symbol occurrences a Swift build recorded in its index store,
through the C API of Xcode's libIndexStore."""

import ctypes
import os
import subprocess
from dataclasses import dataclass

# indexstore_symbol_role_t.
DEFINITION = 1 << 1
REFERENCE = 1 << 2
READ = 1 << 3
WRITE = 1 << 4
IMPLICIT = 1 << 8
CHILD_OF = 1 << 9
OVERRIDE_OF = 1 << 11

# indexstore_symbol_kind_t.
ENUM_CONSTANT = 15
INSTANCE_PROPERTY = 19

_RECORD_DEPENDENCY = 2


class _String(ctypes.Structure):
    _fields_ = [("data", ctypes.c_void_p), ("length", ctypes.c_size_t)]

    def text(self):
        return ctypes.string_at(self.data, self.length).decode()


_UNIT_APPLIER = ctypes.CFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, _String)
_APPLIER = ctypes.CFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)


@dataclass(frozen=True)
class Symbol:
    usr: str
    name: str
    kind: int


@dataclass(frozen=True)
class Occurrence:
    symbol: Symbol
    roles: int
    line: int
    # In UTF-8 bytes from the line's start, counting from 1.
    column: int
    # The symbol this one is declared in, for a declaration.
    parent: Symbol | None


def _library():
    developer = subprocess.run(
        ["xcode-select", "--print-path"], check=True, capture_output=True, text=True
    ).stdout.strip()
    library = ctypes.CDLL(
        os.path.join(developer, "Toolchains/XcodeDefault.xctoolchain/usr/lib/libIndexStore.dylib")
    )
    pointer = ctypes.c_void_p
    signatures = {
        "store_create": (pointer, [ctypes.c_char_p, pointer]),
        "store_units_apply_f": (ctypes.c_bool, [pointer, ctypes.c_uint, pointer, _UNIT_APPLIER]),
        "unit_reader_create": (pointer, [pointer, ctypes.c_char_p, pointer]),
        "unit_reader_dispose": (None, [pointer]),
        "unit_reader_get_main_file": (_String, [pointer]),
        "unit_reader_dependencies_apply_f": (ctypes.c_bool, [pointer, pointer, _APPLIER]),
        "unit_dependency_get_kind": (ctypes.c_int, [pointer]),
        "unit_dependency_get_name": (_String, [pointer]),
        "unit_dependency_get_filepath": (_String, [pointer]),
        "record_reader_create": (pointer, [pointer, ctypes.c_char_p, pointer]),
        "record_reader_dispose": (None, [pointer]),
        "record_reader_occurrences_apply_f": (ctypes.c_bool, [pointer, pointer, _APPLIER]),
        "occurrence_get_symbol": (pointer, [pointer]),
        "occurrence_get_roles": (ctypes.c_uint64, [pointer]),
        "occurrence_get_line_col": (None, [pointer, pointer, pointer]),
        "occurrence_relations_apply_f": (ctypes.c_bool, [pointer, pointer, _APPLIER]),
        "symbol_relation_get_roles": (ctypes.c_uint64, [pointer]),
        "symbol_relation_get_symbol": (pointer, [pointer]),
        "symbol_get_kind": (ctypes.c_int, [pointer]),
        "symbol_get_name": (_String, [pointer]),
        "symbol_get_usr": (_String, [pointer]),
    }
    for name, (result, arguments) in signatures.items():
        function = getattr(library, "indexstore_" + name)
        function.restype = result
        function.argtypes = arguments
    return library


# The name that builds' Xcode settings record the checkout's folder as, so that
# every checkout compiles with the same command lines and shares one cache.
MAPPED_CHECKOUT = "/^checkout/"


class IndexStore:
    def __init__(self, path, checkout):
        self._checkout = os.path.join(checkout, "")
        if not os.path.isdir(path):
            raise SystemExit(f"{path}: no index store. Build with the index on first.")
        self._library = _library()
        self._store = self._library.indexstore_store_create(os.fsencode(path), None)
        if not self._store:
            raise SystemExit(f"{path}: libIndexStore cannot open the index store.")

    def _local(self, recorded):
        if recorded.startswith(MAPPED_CHECKOUT):
            return self._checkout + recorded.removeprefix(MAPPED_CHECKOUT)
        return recorded

    def records(self, wanted):
        """The record of each source file that `wanted(path)` takes, as
        {path: record names}. A record is the occurrences of one version of one
        file; a file compiled into several targets can have several.

        A unit left by an earlier build of a file that was since deleted names a
        main file that is gone, and is skipped."""
        library = self._library
        units = []

        def unit(_context, name):
            units.append(name.text())
            return True

        library.indexstore_store_units_apply_f(self._store, 0, None, _UNIT_APPLIER(unit))
        records = {}

        def dependency(_context, found):
            if library.indexstore_unit_dependency_get_kind(found) == _RECORD_DEPENDENCY:
                path = self._local(library.indexstore_unit_dependency_get_filepath(found).text())
                if wanted(path) and os.path.exists(path):
                    name = library.indexstore_unit_dependency_get_name(found).text()
                    records.setdefault(path, set()).add(name)
            return True

        applier = _APPLIER(dependency)
        for name in units:
            reader = library.indexstore_unit_reader_create(self._store, name.encode(), None)
            if not reader:
                raise SystemExit(f"libIndexStore cannot read the unit {name}.")
            main = self._local(library.indexstore_unit_reader_get_main_file(reader).text())
            if not main or os.path.exists(main):
                library.indexstore_unit_reader_dependencies_apply_f(reader, None, applier)
            library.indexstore_unit_reader_dispose(reader)
        return records

    def occurrences(self, record):
        library = self._library
        reader = library.indexstore_record_reader_create(self._store, record.encode(), None)
        if not reader:
            raise SystemExit(f"libIndexStore cannot read the record {record}.")
        found = []

        def symbol(pointer):
            return Symbol(
                library.indexstore_symbol_get_usr(pointer).text(),
                library.indexstore_symbol_get_name(pointer).text(),
                library.indexstore_symbol_get_kind(pointer),
            )

        def occurrence(_context, each):
            line, column = ctypes.c_uint(), ctypes.c_uint()
            library.indexstore_occurrence_get_line_col(
                each, ctypes.byref(line), ctypes.byref(column)
            )
            parents = []

            def relation(_context, related):
                if library.indexstore_symbol_relation_get_roles(related) & CHILD_OF:
                    parents.append(symbol(library.indexstore_symbol_relation_get_symbol(related)))
                return True

            library.indexstore_occurrence_relations_apply_f(each, None, _APPLIER(relation))
            found.append(
                Occurrence(
                    symbol(library.indexstore_occurrence_get_symbol(each)),
                    library.indexstore_occurrence_get_roles(each),
                    line.value,
                    column.value,
                    parents[0] if parents else None,
                )
            )
            return True

        library.indexstore_record_reader_occurrences_apply_f(reader, None, _APPLIER(occurrence))
        library.indexstore_record_reader_dispose(reader)
        return found
