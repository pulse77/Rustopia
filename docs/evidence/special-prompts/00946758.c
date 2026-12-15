/* TileExtra::GetTamagotchiSick() */

undefined4 __thiscall TileExtra::GetTamagotchiSick(TileExtra *this)

{
  undefined4 uVar1;

  if (this[8] == (TileExtra)0x1f) {
    FinalizeGrowth(this,0);
    uVar1 = *(undefined4 *)(*(long *)(this + 0x78) + 0xc);
  }
  else {
    uVar1 = 0;
  }
  return uVar1;
}
