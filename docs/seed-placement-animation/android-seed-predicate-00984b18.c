/* GameLogicComponent::IsSeedOrSuckerPlantingSeed(ItemInfo*) */

undefined8 __thiscall
GameLogicComponent::IsSeedOrSuckerPlantingSeed(GameLogicComponent *this,ItemInfo *param_1)

{
  ItemInfoManager *this_00;
  long lVar1;

  if (param_1 != (ItemInfo *)0x0) {
    if (*(int *)(param_1 + 4) == 0x13) {
                    /* try { // try from 00984b78 to 00a84b9f has its CatchHandler @ 00984a98 */
      return 1;
    }
    if (*(int *)(param_1 + 4) == 0x70) {
      this_00 = (ItemInfoManager *)GetItemInfoManager();
      lVar1 = GetGameLogic();
      lVar1 = ItemInfoManager::GetItemByIDVerySafe(this_00,*(int *)(lVar1 + 0xc4));
                    /* try { // try from 00984b60 to 00a84b6b has its CatchHandler @ 00984f9c */
      if (*(int *)(lVar1 + 4) == 0x13) {
                    /* try { // try from 00984b6c to 00a84b77 has its CatchHandler @ 00984fa4 */
        return 1;
      }
    }
  }
  return 0;
}
