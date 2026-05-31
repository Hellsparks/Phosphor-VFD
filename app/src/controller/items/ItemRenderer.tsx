import type { SchelmItem } from '../../types/schelm'
import ButtonItem from './ButtonItem'
import ToggleItem from './ToggleItem'
import HoldItem from './HoldItem'
import SliderItem from './SliderItem'
import LabelItem from './LabelItem'

interface Props {
  item: SchelmItem
  viewId: string
}

export default function ItemRenderer({ item, viewId }: Props) {
  switch (item.type) {
    case 'button':  return <ButtonItem item={item} viewId={viewId} />
    case 'toggle':  return <ToggleItem item={item} viewId={viewId} />
    case 'hold':    return <HoldItem   item={item} viewId={viewId} />
    case 'slider':  return <SliderItem item={item} viewId={viewId} />
    case 'label':   return <LabelItem  item={item} />
    case 'image':   return null  // Phase 6
    default:        return null
  }
}
