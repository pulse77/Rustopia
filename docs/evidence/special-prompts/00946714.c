/* TileExtra::GetTamagotchiWater() */

undefined4 __thiscall TileExtra::GetTamagotchiWater(TileExtra *this)

{
  undefined4 uVar1;

  if (this[8] == (TileExtra)0x1f) {
                    /* try { // try from 00946734 to 00a467c7 has its CatchHandler @ 00946734
                       catch() { ... } // from try @ 00946734 with catch @ 00946734
                       catch() { ... } // from try @ 009467d4 with catch @ 00946734 */
    FinalizeGrowth(this,0);
    uVar1 = *(undefined4 *)(*(long *)(this + 0x78) + 4);
  }
  else {
    uVar1 = 0;
  }
  return uVar1;
}
