/* WorldTileMap::ChooseVisual(int, int) */

void __thiscall WorldTileMap::ChooseVisual(WorldTileMap *this,int param_1,int param_2)

{
  int iVar1;

  if ((param_2 | param_1) < 0) {
    ChooseVisual(this,(Tile *)0x0);
    return;
  }
  iVar1 = (int)*(undefined8 *)(this + 8);
  if (param_1 < iVar1) {
    if (param_2 < (int)((ulong)*(undefined8 *)(this + 8) >> 0x20)) {
      ChooseVisual(this,(Tile *)(*(long *)(this + 0x18) + (long)(param_1 + iVar1 * param_2) * 0x80))
      ;
      return;
    }
    ChooseVisual(this,(Tile *)0x0);
    return;
  }
  ChooseVisual(this,(Tile *)0x0);
  return;
}
