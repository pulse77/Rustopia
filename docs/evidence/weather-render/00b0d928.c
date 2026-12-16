
/* Background_Customizable::AddForegroundObject(Background_Customizable::RenderObject) */

void __thiscall
Background_Customizable::AddForegroundObject(Background_Customizable *this,RenderObject *param_2)

{
  if (*(RenderObject **)(this + 600) != *(RenderObject **)(this + 0x260)) {
                    /* catch() { ... } // from try @ 00b0bdec with catch @ 00b0d948 */
    RenderObject::RenderObject(*(RenderObject **)(this + 600),param_2);
                    /* catch() { ... } // from try @ 00b0cd98 with catch @ 00b0d950 */
    *(long *)(this + 600) = *(long *)(this + 600) + 0x428;
    return;
  }
  std::
  vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
  ::_M_emplace_back_aux<Background_Customizable::RenderObject_const&>
            ((vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
              *)(this + 0x250),param_2);
  return;
}

