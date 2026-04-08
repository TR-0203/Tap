import type { FC } from 'react';

export interface UserCardProps {
  name: string;
  avatar?: string;
  description?: string;
}

/**
 * 用户卡片组件
 * 纯函数组件，使用 Tailwind CSS 类名
 */
export const UserCard: FC<UserCardProps> = ({ name, avatar, description }) => {
  return (
    <div className="flex items-center gap-4 p-4 bg-white rounded-lg shadow-md border border-gray-100">
      {avatar && (
        <img
          src={avatar}
          alt={name}
          className="w-12 h-12 rounded-full object-cover"
        />
      )}
      <div className="flex-1 min-w-0">
        <h3 className="text-base font-semibold text-gray-900 truncate">{name}</h3>
        {description && (
          <p className="text-sm text-gray-500 truncate">{description}</p>
        )}
      </div>
    </div>
  );
};
