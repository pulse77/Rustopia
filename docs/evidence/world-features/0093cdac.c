/* Tile::IsProvider() */

bool __thiscall Tile::IsProvider(Tile *this)

{
  if (*(long *)(this + 0x28) != 0) {
    return *(char *)(*(long *)(this + 0x28) + 8) == '\t';
  }
  return false;
}
