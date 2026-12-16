/* Tile::IsSolar() */

bool __thiscall Tile::IsSolar(Tile *this)

{
  if (*(long *)(this + 0x28) != 0) {
    return *(char *)(*(long *)(this + 0x28) + 8) == '\x1a';
  }
  return false;
}
