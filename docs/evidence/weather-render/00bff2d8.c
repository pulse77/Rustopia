
/* Background_Mascot::SetupMascotIDs(int, int) */

void __thiscall Background_Mascot::SetupMascotIDs(Background_Mascot *this,int param_1,int param_2)

{
  undefined4 *puVar1;
  uint uVar2;
  undefined4 uVar3;
  ItemInfoManager *pIVar4;
  long lVar5;
  long lVar6;
  int iVar7;
  undefined4 *puVar8;
  
                    /* try { // try from 00bff2e8 to 00cff2f7 has its CatchHandler @ 00bffab4 */
  *(int *)(this + 0x26c) = param_1;
  *(int *)(this + 0x270) = param_2;
  if (param_1 == 0) {
                    /* try { // try from 00bff2f8 to 00cff307 has its CatchHandler @ 00bffabc */
    param_1 = 0;
    *(undefined4 *)(this + 0x26c) = 2;
  }
  pIVar4 = (ItemInfoManager *)GetItemInfoManager();
  iVar7 = *(int *)(this + 0x26c);
  if ((param_1 & 1U) == 0) {
    iVar7 = iVar7 + 1;
  }
  lVar5 = ItemInfoManager::GetItemByIDSafe(pIVar4,iVar7);
  if (lVar5 != 0) {
    pIVar4 = (ItemInfoManager *)GetItemInfoManager();
    lVar6 = ItemInfoManager::GetItemByIDSafe(pIVar4,*(int *)(this + 0x270) + 1);
    *(undefined4 *)(this + 0x294) = *(undefined4 *)(lVar5 + 0x94);
                    /* try { // try from 00bff338 to 00cff33f has its CatchHandler @ 00bffa58 */
    if ((lVar6 == 0) || ((int)*(ulong *)(this + 0x270) == 0)) {
                    /* try { // try from 00bff364 to 00cff373 has its CatchHandler @ 00bffb24 */
      *(undefined4 *)(this + 0x298) = *(undefined4 *)(lVar5 + 0x94);
      puVar8 = (undefined4 *)(lVar5 + 0x98);
      *(undefined4 *)(this + 0x29c) = *puVar8;
    }
    else {
                    /* try { // try from 00bff340 to 00cff353 has its CatchHandler @ 00bffb14 */
      *(undefined4 *)(this + 0x298) = *(undefined4 *)(lVar6 + 0x94);
      puVar1 = (undefined4 *)(lVar5 + 0x98);
      puVar8 = (undefined4 *)(lVar6 + 0x98);
                    /* try { // try from 00bff354 to 00cff363 has its CatchHandler @ 00bffb1c */
      if ((*(ulong *)(this + 0x270) & 0xff0000000000) != 0) {
        lVar5 = lVar6;
      }
      *(undefined4 *)(this + 0x29c) = *puVar1;
    }
    *(undefined4 *)(this + 0x2a0) = *puVar8;
    uVar2 = *(uint *)(lVar5 + 0x98);
    uVar3 = Background_Pineapple::ConvertToValidSky(*(uint *)(lVar5 + 0x94),false);
    *(undefined4 *)(this + 0x27c) = uVar3;
                    /* try { // try from 00bff394 to 00cff39f has its CatchHandler @ 00bffa58 */
    uVar3 = Background_Pineapple::ConvertToValidSky(uVar2,false);
    *(undefined4 *)(this + 0x280) = uVar3;
  }
  return;
}

