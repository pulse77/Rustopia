/* TileExtra::GetTamagotchiFood() */

undefined4 __thiscall TileExtra::GetTamagotchiFood(TileExtra *this)

{
  undefined4 uVar1;

  if (this[8] == (TileExtra)0x1f) {
    FinalizeGrowth(this,0);
    uVar1 = **(undefined4 **)(this + 0x78);
  }
  else {
    uVar1 = 0;
  }
  return uVar1;
}
