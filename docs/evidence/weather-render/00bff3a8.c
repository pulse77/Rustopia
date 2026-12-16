
/* Background_Mascot::SetupFromTile(Tile*, int, int) */

void __thiscall
Background_Mascot::SetupFromTile(Background_Mascot *this,Tile *param_1,int param_2,int param_3)

{
  byte bVar1;
  short sVar2;
  ItemInfoManager *this_00;
  long lVar3;
  
                    /* try { // try from 00bff3ac to 00cff3cf has its CatchHandler @ 00bffa60 */
                    /* try { // try from 00bff3e4 to 00cff3eb has its CatchHandler @ 00bffa58 */
  if (((param_1 == (Tile *)0x0) || (*(long *)(param_1 + 0x28) == 0)) ||
     (sVar2 = Tile::GetItemID(param_1), sVar2 != 0x1888)) {
    this[0x275] = (Background_Mascot)0x0;
                    /* try { // try from 00bff444 to 00cff44b has its CatchHandler @ 00bffa58 */
    this[0x274] = (Background_Mascot)0x1;
    *(undefined4 *)(this + 0x288) = 0x42480000;
    goto LAB_00bff44c;
  }
                    /* try { // try from 00bff3ec to 00cff3ff has its CatchHandler @ 00bffb6c */
  bVar1 = *(byte *)(*(long *)(param_1 + 0x28) + 9);
                    /* try { // try from 00bff400 to 00cff40f has its CatchHandler @ 00bffb74 */
  this[0x274] = (Background_Mascot)(bVar1 & 1);
  this[0x275] = (Background_Mascot)(bVar1 >> 1 & 1);
  if (*(int *)(this + 0x26c) == 0) {
LAB_00bff41c:
    *(undefined4 *)(this + 0x26c) = 2;
  }
  else {
    this_00 = (ItemInfoManager *)GetItemInfoManager();
                    /* try { // try from 00bff410 to 00cff41f has its CatchHandler @ 00bffb7c */
    lVar3 = ItemInfoManager::GetItemByIDSafe(this_00,*(int *)(this + 0x26c));
    if (lVar3 == 0) goto LAB_00bff41c;
  }
  *(float *)(this + 0x288) = (float)*(int *)(*(long *)(param_1 + 0x28) + 0xc);
LAB_00bff44c:
                    /* try { // try from 00bff44c to 00cff45f has its CatchHandler @ 00bffbc4 */
  *(undefined4 *)(this + 0x284) = 0;
  SetupMascotIDs(this,param_2,param_3);
                    /* try { // try from 00bff460 to 00cff46f has its CatchHandler @ 00bffbcc */
                    /* try { // try from 00bff474 to 00cff47f has its CatchHandler @ 00bffbd4 */
                    /* WARNING: Could not recover jumptable at 0x00bff47c. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(long *)this + 0x18))(this,1);
  return;
}

